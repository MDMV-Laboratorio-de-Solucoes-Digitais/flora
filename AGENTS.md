# Repository Guidelines

## Project Overview

Flora is an AGPL-3.0-or-later, self-hostable corporate suite: a Rust/Axum API on PostgreSQL 18 and one canonical SvelteKit 3 / Svelte 5 frontend in `apps/frontend`. The target is lean single-VPS operation ("Seed") that scales to Sprout → Grove → Forest without changing the stack. Tenant isolation and trait-driven services are first-class; UI copy is pt-BR (`apps/frontend/src/lib/i18n/pt-BR.ts`), with English only for technical terms (OIDC, JWT, API, slug).

Run commands from the repository root. The workspace-root `src/main.rs` is a placeholder that prints `"Hello, world!"`; the real API entry point is `flora-api/src/main.rs`.

## Architecture & Data Flow

Rust workspace (edition 2024, resolver 3, Rust 1.98.1):

| Crate | Role |
|---|---|
| `flora-core` | Config, SQLx pool/migrations, errors, models, `Pg*Repository`, trait seams, services, storage, JWT/PKCE helpers, tenant RLS transaction |
| `flora-api` | HTTP surface, auth extractors, tenant guards, OIDC, realtime hub, state/DI, HITL adapter |
| `flora-messaging` | Optional Valkey Pub/Sub capability |
| `flora-search` | Optional Meilisearch capability (dormant in Seed) |
| `flora-tests` | DB contract + non-DB integration tests, OIDC mock |
| root `flora` | Placeholder binary |

**Startup** (`flora-api/src/main.rs`): `tracing_subscriber` → `Config::load()` + `validate()` → `create_pool()` → `run_migrations()` (`sqlx::migrate!("./src/migrations/sql")`) → `AppState::new()` → `TcpListener::bind()` → `axum::serve(listener, routes::create_router(state).into_make_service_with_connect_info::<SocketAddr>())`.

**Request path**: handler in `flora-api/src/routes/*.rs` receives `State<AppState>` + `AuthExtractor`, calls `auth.require_org()` and `tenant::ensure_*_in_org()` / `*_in_tx` guards, then uses an `Arc<XService>` or builds a `PgXRepository` from `state.db_pool`. SQLx returns `flora_core::Result<T>`, mapped to DTO/JSON. Auth is per-handler via extractors, not a router-level middleware — every new protected handler must add it.

Routes are not 1:1 with modules: `org.rs` → `/api/v1/organizations`, `rbac.rs` → `/api/v1/roles`, `bootstrap.rs` mounted at `/api/v1` serves `/bootstrap` + `/bootstrap/status`, `websocket.rs` serves both `/ws` and `/api/v1/ws`. Unauthenticated probes: `/health`, `/health/ready` (DB `SELECT 1`, 503 on failure), `/health/live`, `/metrics`, `/llms.txt`; plus `GET /api/v1/auth/login`, `POST /api/v1/auth/password/login`, `GET /api/v1/auth/callback`, `POST /api/v1/auth/refresh`, and `GET /api/v1/bootstrap/status`. `POST /api/v1/bootstrap` is the one-shot first-seed endpoint.

**Tenant authority**: the organization comes from the verified DB session (`jti` rechecked per request), never from a trusted header. `x-workspace-id` is a lenient selector (invalid UUID ignored) that must still pass `ensure_workspace_in_org`; `X-Organization-ID` is CORS-allowed but is not an authorization input. `require_org()` returns the session organization and path/body org ids are compared against it before they can become a tenant GUC; `OrgContext`/WS also prove membership. `organizations.idp_org_id` (UNIQUE, nullable) maps the IdP organization to the Flora tenant (schema/repository ready; OIDC callback wiring remains a follow-up) but is a selector, not proof. RLS is enabled **and forced** on the 14 tenant tables with RESTRICTIVE `flora_tenant_isolation` policies keyed on the transaction-local `app.current_organization_id` GUC (`NULLIF(current_setting(..., true), '')::uuid`, fail-closed); the app role `flora_app` is `NOBYPASSRLS` (`scripts/db/bootstrap_tenant_roles.sql`). The runtime pool still connects as superuser until the ADR-0006 rollout switch, so application-level `WHERE organization_id = ?` remains the primary filter; a non-superuser table owner would be subject to `FORCE`; the API checks the runtime role at startup and fails closed. `flora-core/src/rls.rs` (`begin_tenant`/`TenantTx`, transaction-local `set_config('app.current_organization_id', …, true)`) is the only sanctioned GUC writer. Note: `ensure_workspace_in_org` fails closed as `Error::Validation` (422), not 403.

**Identity**: OIDC PKCE S256 + verified ID token/JWKS + DB-backed sessions; JWT signature/expiry alone is never sufficient. Local Argon2id password login is a bootstrap/recovery fallback. `FLORA_BOOTSTRAP__ADMIN_EMAIL=*` is a one-shot wildcard opt-in targeting the earliest-created Admin/Owner in a non-system org; consumption is code-enforced and the ADR-0007 expiry (2026-11-29) is date-enforced in config validation and the login wildcard branch; remove the env vars after recovery.

**Realtime**: `/ws` checks `Origin` against the exact `FLORA_APP__CORS_ORIGINS` allowlist before auth; missing origin is allowed, `null`/unparseable/or unlisted origins are denied. Accepts `Authorization: Bearer` first, then `?token=`, rejects a nil org, and revalidates the DB session periodically and on messages. The in-process `broadcast` hub (`HUB_CAPACITY = 256`) is best-effort; lagging clients recover via REST.

**Search**: `/api/v1/search` always answers from Postgres FTS with `source: "postgres"`; Meilisearch is dormant. Membership is checked inside the tenant transaction; query is trimmed; `limit` defaults to 20 and is capped at 50. Empty query returns empty results.

**Errors**: `flora_core::Error` → `{"error": ..., "message": ...}`, plus `field` on validation and `size`/`max` on file-too-large. `Error::from_sqlx` maps `23505` → `DuplicateEntry`, `23503` → `Database`, `RowNotFound` → `Database`. Statuses: 400 missing org/workspace context; 401 auth/session/invalid credentials; 403 forbidden/cross-org/channel-not-accessible; 404 not-found variants; 409 duplicate/invalid input; 413 file too large; 415 file type; 422 validation (including cross-org workspace selector); 429 quota/rate limit; 503 OIDC/service unavailable (sanitized body); 500 DB/migration/storage/search/messaging/notification/config/I/O/internal.

**Config**: exactly eight Figment sections — `app`, `hitl`, `bootstrap`, `database`, `oidc`, `storage`, `search`, `messaging`; env prefix `FLORA_`, nested keys with `__` (e.g. `FLORA_DATABASE__POSTGRES_URL`). Only defaults + environment are merged; the module docstring claiming `.env`/YAML loading is stale. Unknown keys are ignored. CORS entries must be exact `scheme://host[:port]` values; `*` is rejected and credentials are disabled. `FLORA_HITL__HMAC_SECRET` must be ≥32 chars when set; empty disables HITL.

**Side effects**: notifications, hub publish, and Valkey publish are best-effort and must never fail the primary write; search/messaging init degrades with warnings. HTTP rate limiting uses one in-process `RateLimiterState` per node: with a Valkey connection it shares atomic `INCR`+`EXPIRE` counters (`ratelimit:*` keys) behind a 100 ms timeout and a 5 s cooldown, otherwise it falls back to an in-memory sliding window pruned at `IN_MEMORY_PRUNE_THRESHOLD` (live buckets are never evicted). Client IP trusts forwarding headers only when `FLORA_APP__TRUSTED_PROXY_HOPS` counts the proxies in front (default 0 = peer-only, fail-closed).

**Frontend**: runtime config resolves `globalThis.__FLORA_CONFIG__.apiBaseUrl` → `VITE_API_URL` → `http://localhost:3000`. `ApiError` carries status/code/field/body; UI errors go through `backendErrorMessage()`/`apiErrorMessage()` from `$lib/i18n`. Route groups: `(app)`, `(auth)`, `(marketing)`, `demo`.

## Key Directories

| Path | Purpose |
|---|---|
| `flora-core/src/{config,models,repositories,traits,services,storage,utils}`, `database.rs`, `error.rs`, `rls.rs`, `migrations/sql` | Config validation, domain types, `Pg*Repository`, trait seams, services, JWT/PKCE helpers, tenant GUC, forward-only SQL |
| `flora-core/src/bin/flora-mint-session.rs` | `dev-mint`-gated CLI that mints browser `storageState` for E2E |
| `flora-api/src/{routes,extractors,state,middleware,tenant,oidc,realtime,adapters}` | HTTP surface, auth extraction, DI wiring, CORS/rate limit, BOLA guards, OIDC, realtime hub, HITL receipt adapter |
| `flora-tests/src/{contract,integration}` + `oidc_mock.rs` | 15 ignored DB contract modules; 9 non-DB integration modules; local Ed25519 OIDC IdP |
| `apps/frontend/src/{lib,routes}` | API/WS clients, rune stores, pt-BR i18n, components, route groups |
| `apps/frontend/tests/{unit,integration,e2e}`, `apps/frontend/playwright/` | Vitest projects, Playwright smoke (`*.e2e.ts` + `seed.setup.ts`), session minting and seed setup |
| `apps/frontend/AGENTS.md` | Frontend-specific rules: browser baseline, Bun vs npm/Docker lockfiles, pinned `modern-web-guidance` skill and telemetry opt-out |
| `scripts/ci/`, `scripts/deploy/` | Authoritative merge-gate guard, deploy-contract guard, read-only live preflight |
| `specs/<NNN-slug>/`, `.specify/{assessments,validations,releases,bugs,memory}` | SDD lifecycle artifacts and append-only records |
| `docs/{governance,research,adr}`, `docs/PROGRESSO.md` | Decisions, runbooks, research notes, append-only progress ledger |
| `design-system/MASTER.md` | Brand/UI tokens and component direction (shadcn-svelte, Tailwind, Svelte 5) |
| `supply-chain/` | `cargo-vet` config/audits (`config.toml`, `audits.toml`, `imports.lock`) |

## Development Commands

Rust commands from the repo root; frontend commands from `apps/frontend`.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check bans licenses sources
cargo build --workspace && cargo test --workspace
cargo run -p flora-api

python3 scripts/ci/check_gate_integrity.py          # local oracle
python3 scripts/ci/check_gate_integrity.py --remote # + live branch protection (needs gh + network)
python3 scripts/ci/check_deploy_workflows.py
python3 scripts/ci/check_deploy_workflows.py --self-test
FLORA_WEB_URL=https://flora.mdmv.qzz.io FLORA_API_URL=https://flora-api.mdmv.qzz.io \
  python3 scripts/deploy/check_endpoints.py --timeout 8

docker compose up -d postgres                 # default profile: Postgres 18 only
docker compose --profile realtime up -d       # + Valkey
docker compose --profile search up -d         # + Meilisearch
```

DB contracts need PostgreSQL 18 (`uuidv7()` in the init migration):

```bash
export FLORA_DATABASE__POSTGRES_URL='postgres://postgres:postgres@127.0.0.1:5432/flora'
export DATABASE_URL="$FLORA_DATABASE__POSTGRES_URL"
cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1
```

Frontend:

```bash
bun install && bun run check && bun run lint
bun run test:unit -- --run --project server
bun run build
bun run test:e2e
```

## Code Conventions & Common Patterns

- **Rust naming/types**: `snake_case` / `PascalCase` / `UPPER_SNAKE_CASE`; `thiserror::Error` in libraries, `anyhow` at process boundaries and in `AppState::new`; always `Result<T, E>`. Use `Uuid::now_v7()` for IDs, lowercase emails, SQLx `.bind().await.map_err(Error::from_sqlx)`. Migrations are append-only — a schema change also needs matching model, repository, contracts, and gate floors.
- **Lints are strict**: workspace denies `unsafe_code`, `missing_docs`, `missing_debug_implementations`, `unreachable_pub`, `unused_results`, `unused_qualifications`, `trivial_casts`, `trivial_numeric_casts`, `unused_extern_crates`; clippy `all`/`pedantic` denied, `nursery` warn; denies `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `allow_attributes`, `allow_attributes_without_reason`, `unreachable`, `fallible_impl_from`, `clone_on_ref_ptr`, `dbg_macro`, `use_self`, `wildcard_dependencies`, `multiple_crate_versions`; `print_stdout` warn. Use narrow `#[expect(clippy::lint, reason = "...")]`, never a bare `#[allow]`. No `rustfmt.toml`/`clippy.toml`; rustfmt defaults.
- **DI/layers**: `AppState` exposes concrete `Arc<XService>` fields plus optional capabilities (`search_service`, `messaging_service`, `valkey`, `oidc_transactions`, `realtime_hub`); trait objects are locals inside `AppState::new`, which returns `anyhow::Result<Self>`. `Pg<Domain>Repository` implements `<Domain>Repository`; services are `<Domain>Service`; route modules expose `create_<domain>_router()`; HITL uses `HitlReceiptPort`/`HitlReceiptAdapter`.
- **Frontend**: Svelte 5 runes are forced by `vite.config.ts` — no `export let` or `on:click`; use runes, `onclick`, `cn()` from `$lib/utils`, `@lucide/svelte` icons, strict TS props/returns. Strings via `t['chave']`; errors via `backendErrorMessage()`/`apiErrorMessage()`.
- **Evidence**: dated append-only notes; `[EV]` = observed, `[NV]` = not validated (remote/CI/production state), `[INF]` = inference. Corrections are new entries, never rewrites.
- **SDD/Git**: assessment/intake → research → `decision.md` (`Veredito: go`, R1) → `specs/NNN-slug/{spec,plan,tasks,checklist,analyze,converge}.md` → implement → `.specify/validations/NNN-slug/validate.md` (R4) → `.specify/releases/NNN-slug/release.md` (R7). Bugs: `.specify/bugs/<slug>/{assessment,fix,test}.md`; decisions: `docs/adr/000N-slug.md`. Conventional Commits (usually pt-BR), explicit `git add <file>` (never `.`/`-A`), one file per commit, no force-push; branches `feature/NNN-slug` or `username/task-description`.
- **Governance**: green required checks allow autonomous merge to `dev` (ADR-0003), with `python3 scripts/ci/check_gate_integrity.py` as the authoritative oracle. `dev→main` promotion, release/tagging, branch protection/CODEOWNERS, secrets, and deploy credentials remain human/SE decisions. Never weaken a gate, floor, timeout, or protection to get green.

## Important Files

| Path | Why it matters |
|---|---|
| `Cargo.toml` | Workspace members, edition 2024, Rust 1.98.1 pin, lint policy, six-manifest version lockstep |
| `flora-api/src/main.rs`, `flora-api/src/routes/mod.rs` | Startup chain and public/protected route map |
| `flora-api/src/extractors/auth.rs`, `flora-api/src/tenant.rs` | Bearer/JWT/session authority and BOLA guards |
| `flora-api/src/state/app_state.rs`, `flora-api/src/realtime.rs` | Service/capability wiring; best-effort realtime hub |
| `flora-core/src/error.rs`, `flora-core/src/config/mod.rs` | Canonical HTTP errors; eight-section `FLORA_*` loading/validation |
| `flora-core/src/rls.rs`, `flora-core/src/migrations/sql/20240818000001_init_schema.sql`, `.../20261206000500_tenant_isolation_rls.sql` | Tenant transaction GUC; base schema with PG18 `uuidv7()` defaults; `idp_org_id` mapping, FORCE RLS and RESTRICTIVE tenant policies |
| `scripts/db/bootstrap_tenant_roles.sql` | One-shot superuser bootstrap of `flora_owner`/`flora_app` (`NOBYPASSRLS`) + grants; password from the vault, never versioned |
| `scripts/ci/check_gate_integrity.py`, `scripts/ci/check_deploy_workflows.py` | Merge-gate guard (dynamic floors) and deploy-contract guard |
| `.github/workflows/ci.yml`, `.github/workflows/rust.yml` | Required contexts and exact 15 DB legs (156 contracts; `db-tests` also runs a Valkey service for the `ratelimit` leg) |
| `.specify/memory/constitution.md`, `docs/adr/` | Governance authority; ADR-0003 merge rule |
| `apps/frontend/src/lib/api/client.ts`, `apps/frontend/src/lib/i18n/pt-BR.ts` | API origin/auth/errors; canonical UI strings |
| `apps/frontend/vite.config.ts`, `apps/frontend/docker-entrypoint.sh` | Runes/Vitest config; runtime `config.js` generation |
| `apps/frontend/playwright.config.ts`, `apps/frontend/playwright/global-setup.ts` | E2E servers, retries/workers, session minting |
| `deny.toml`, `Dockerfile`, `docker-compose.yml` | Supply-chain policy, API image, local dependency profiles |
| `dev-seed.sql`, `test-flora.sh` | Deterministic local seed and manual API smoke script |

## Runtime/Tooling Preferences

- **Rust 1.98.1, edition 2024, resolver 3**; the pin lives in `Cargo.toml`, CI, and `Dockerfile` (`rust:1.98.1-slim`). There is no `rust-toolchain` file. PostgreSQL 18+ is mandatory.
- **Compose profiles**: default `postgres` (`postgres:18-alpine`, `127.0.0.1:5432`, database `flora`), `realtime` (Valkey 8, `127.0.0.1:6379`), `search` (Meilisearch v1.12, `127.0.0.1:7700`). No app services in Compose — run the API with `cargo run -p flora-api`.
- **Frontend**: Node 22 in Docker (`node:22-alpine`, `npm ci`, `engine-strict=true` in `.npmrc`); CI uses Bun (`bun install --frozen-lockfile`; `bun-version: latest` is floating). Both `bun.lock` and `package-lock.json` must stay in sync when dependencies change. `engines.node` is `>=22.20.0`; there is no `packageManager` field. SvelteKit config lives in `vite.config.ts` (no `svelte.config.*`). Current majors: Svelte ^5.57.1, SvelteKit ^3.1.1, Vite ^8.0.16, Tailwind ^4.3.0, TypeScript ^6.0.3, Vitest ^4.1.8, Playwright ^1.60.0.
- **Runtime config injection**: `apps/frontend/docker-entrypoint.sh` writes `build/config.js` and `build/client/config.js` from `FLORA_API_BASE_URL`, removes stale precompressed copies, and patches the adapter-node asset table before importing `build/index.js`; do not assume a static baked config.
- **Required checks**: `frontend-build` (`ci.yml`), `rust-build`, `db-tests`, `dependency-review` (`rust.yml`, PR-only). Advisory: `e2e-browser`, `supply-chain-vet` (cargo-vet), OSV scan, branch-protection audit. Four Coolify deploy workflows are branch-guarded, tag images `:<env>` + `:${{ github.sha }}`, fail closed on missing webhooks, use `cancel-in-progress: false`, and keep `workflow_dispatch` as backup; `mirror-to-forgejo.yml` one-way mirrors `dev`/`main`/`v*` tags to Forgejo (not a required check).
- **Release tags** `vX.Y.Z` assert all six Rust manifests share the same version; the release workflow generates/validates a CycloneDX SBOM and publishes a draft. No root `verify.sh`, no nextest config, no pytest suite, no percentage coverage tool.
- **Supply chain**: `cargo deny check bans licenses sources` uses `deny.toml` (AGPL/MIT/Apache/BSD/ISC/MPL/Unlicense/CC0/Zlib/Unicode allowed; `multiple-versions = warn`; crates.io only). `cargo-vet` data lives under `supply-chain/`.

## Testing & QA

- **Rust unit tests** live in `#[cfg(test)]` modules across crates; `flora-core/tests/models.rs` aggregates model tests. Proptest lives in `flora-core` (`models/role.rs`, `models/mod.rs`, `config/bootstrap.rs`).
- **DB contracts** live in `flora-tests/src/contract/*.rs` (15 modules), are `#[ignore = "requires Postgres; ..."]`, named `db_<action>_<result>`, and run with `-- --ignored --test-threads=1` with both `FLORA_DATABASE__POSTGRES_URL` and `DATABASE_URL` set. Most share the env DB with unique fixtures (`Uuid::now_v7()`, random emails/slugs/jtis); bootstrap contracts create a fresh temporary database per test and drop it.
- **Non-DB integration** modules (9): `cross_story, files, messaging, notifications, rbac, registration, search, tasks, workspace`; compiled and run by normal `cargo test`.
- **Gate oracle**: `check_gate_integrity.py` runs `cargo test -p flora-tests -- --ignored --list` and matches `run_leg <label> <filter> <floor>` entries in `rust.yml` by prefix. Current legs (floors): auth 28, messaging 14, dms 24, websocket 12, search 9, notifications 6, files 9, tasks 13, workspace 3, rbac 7, bootstrap 13, notes 3, hitl 3, ratelimit 3, tenant_isolation 9 (15 legs, 156 total). Adding/removing an ignored test requires updating `rust.yml`, `FLOORS` in `scripts/ci/check_gate_integrity.py`, and the expected count.
- **Frontend tests**: Vitest 4 with `expect.requireAssertions: true`; `server` project (node) is the only required CI project; `client` (headless Chromium via `@vitest/browser-playwright`) is advisory. Run `bun run test:unit -- --run --project server` for the required slice; `bun run test:unit -- --run` runs both.
- **Playwright E2E** (`apps/frontend/tests/e2e/*.e2e.ts`) applies `dev-seed.sql` and `scripts/dev-smoke-session.sql`, mints browser auth with `flora-mint-session --features dev-mint`, and validates the token against `GET /api/v1/organizations`. Config: `retries: 0`, `workers: 1`, `forbidOnly` in CI, because `select-organization` revokes the injected `jti` and rotates the session. Default origins are `127.0.0.1:3000` (API) and `127.0.0.1:4173` (web); the `e2e-browser` CI job is advisory.
- **A11y**: `seed-flow.e2e.ts` runs axe-core WCAG 2.2 AA scans (19 audit calls) and fails on any finding via `expect(findings).toEqual([])`; results are annotated as `wcag-axe`.
- **No coverage threshold** is configured. Green local checks never prove remote/CI/deploy status — record remote state as `[NV]`.
