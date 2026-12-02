# Repository Guidelines

## Project Overview

Flora is an AGPL-3.0, self-hostable modular corporate suite: a Rust/Axum API backed by PostgreSQL 18 and one canonical SvelteKit 3 / Svelte 5 frontend in `apps/frontend`. The goal is lean single-VPS operation ("Seed") that scales to Sprout → Grove → Forest without changing the stack; tenant isolation and trait-driven services are first-class.

Work in `/home/luis/development/MDMV/projetos/flora`; `projetos/Arquivados/flora` is a docs fragment, not this repo. The real API entry point is `flora-api/src/main.rs` (the workspace-root `src/main.rs` is a placeholder that prints `"Hello, world!"`). Canonical UI language is pt-BR (`apps/frontend/src/lib/i18n/pt-BR.ts`); English is limited to technical terms (OIDC, JWT, API, slug).

## Architecture & Data Flow

Rust workspace (edition 2024, resolver 3, Rust 1.98.1): `flora-core` (config, database, errors, migrations, models, repositories, RLS, services, storage, traits, utils), `flora-api` (HTTP surface, extractors, state, middleware, OIDC, tenant guards, realtime), `flora-messaging` / `flora-search` (optional capabilities), `flora-tests` (contract + integration), plus the root package `flora` (placeholder binary). `flora-api` depends on `flora-core`, `flora-messaging` and `flora-search`; both optional crates depend on `flora-core`.

Startup (`flora-api/src/main.rs`): `tracing_subscriber` → `Config::load()` + `validate()` → `create_pool()` → `run_migrations()` (`sqlx::migrate!("./src/migrations/sql")`) → `AppState::new()` → `TcpListener::bind()` → `axum::serve(listener, routes::create_router(state))`.

Request path: a handler in `flora-api/src/routes/*.rs` takes `State<AppState>` + `AuthExtractor`, calls `require_org()` and `tenant::ensure_*_in_org()` / `*_in_tx` guards, then reaches an `Arc<XService>` or a `PgXRepository` built from `state.db_pool`; SQLx runs the query and the handler maps `flora_core::Result<T>` to a DTO/`Json`. Route protection is per-handler via extractors, not a router-level auth middleware — new handlers must add it.

Routes are not 1:1 with modules: `org.rs` → `/api/v1/organizations`, `rbac.rs` → `/api/v1/roles`, `bootstrap.rs` is mounted at `/api/v1` and defines `/bootstrap` + `/bootstrap/status`, `websocket.rs` → both `/ws` and `/api/v1/ws`. Unauthenticated probes: `/health`, `/health/ready` (DB `SELECT 1`, 503 on failure), `/health/live`, `/metrics`, `/llms.txt`; plus `GET /api/v1/auth/login`, `POST /api/v1/auth/password/login`, `GET /api/v1/auth/callback`, `POST /api/v1/auth/refresh`, and `GET /api/v1/bootstrap/status`.

Tenant authority: the org comes from the validated DB session (`jti` rechecked on every request), never a trusted header. `x-workspace-id` is a lenient selector (invalid UUID → ignored) that must still be checked with `ensure_workspace_in_org`; `X-Organization-ID` is not an authorization input. RLS is enabled on 11 tenant tables but has no active policies — application-level `WHERE organization_id = ?` is the isolation. `flora-core/src/rls.rs` (`begin_tenant`/`TenantTx`, transaction-local `set_config('app.current_organization_id', …, true)`) is the defense-in-depth seam used by search and transactional guards.

Identity: OIDC PKCE S256 + verified ID token/JWKS + DB sessions; JWT signature/expiry alone is never sufficient. Local Argon2id fallback for bootstrap recovery. `FLORA_BOOTSTRAP__ADMIN_EMAIL=*` is a one-shot wildcard opt-in targeting the earliest-created Admin/Owner in a non-system org; one-shot consumption is code-enforced, while the documented policy expiry (`2026-11-29T23:59:59Z`) is not date-enforced — remove the env vars.

Realtime: `/ws` checks `Origin` against the exact `FLORA_APP__CORS_ORIGINS` allowlist before auth (missing origin allowed, `null`/unparseable denied), accepts `Authorization: Bearer` then `?token=`, rejects a nil org, and revalidates the DB session periodically and on messages. The in-process `broadcast` hub (capacity 256) is best-effort; lagging clients catch up via REST.

Search: `/api/v1/search` always answers from Postgres FTS with `source: "postgres"`; Meilisearch is dormant. Membership is required, query trimmed, limit 20 by default and capped at 50 (route hardcodes 20/50; `SearchConfig` defaults differ).

Errors: `flora_core::Error` / `Result<T>` → `{"error": ..., "message": ...}` plus `field` on validation and `size`/`max` on file-too-large. `Error::from_sqlx` maps `23505` → DuplicateEntry, `23503` → Database, `RowNotFound` → Database. Notable statuses: 400 missing context, 403 cross-org, 409 duplicate/invalid input, 413/415 file errors, 422 validation, 429 quota/rate limit, 503 OIDC/service unavailable, 500 DB/storage/search/config.

Config: exactly eight Figment sections (`app`, `hitl`, `bootstrap`, `database`, `oidc`, `storage`, `search`, `messaging`), prefix `FLORA_`, nested keys with `__` (e.g. `FLORA_DATABASE__POSTGRES_URL`). No `.env` auto-load — the module docstring claiming `.env`/YAML support is stale; unknown keys are ignored. CORS must be exact `scheme://host[:port]` values; `*` is rejected and credentials are not enabled. `FLORA_HITL__HMAC_SECRET` must be ≥32 chars (empty disables; `Debug` redacts it).

Side effects: notifications, hub publish and Valkey publish are best-effort and must never fail the primary write; search/messaging init degrades with warnings. HTTP rate limiting uses the router's default in-memory `RateLimiterState`, not `state.valkey`.

## Key Directories

|Path|Purpose|
|---|---|
|`flora-core/src/{config,models,repositories,traits,services,storage,utils}`, `flora-core/src/{database.rs,error.rs,rls.rs}`, `flora-core/src/migrations/sql`|Config validation, forward-only SQL, domain types, `Pg*Repository`, trait seams, business services, JWT/PKCE/validation helpers, tenant transaction GUC|
|`flora-core/src/bin/flora-mint-session.rs`|`dev-mint`-gated CLI that mints browser `storageState` for E2E|
|`flora-api/src/{routes,extractors,state,middleware,tenant,oidc,realtime,adapters}`|HTTP surface, auth extraction, DI wiring, CORS/rate limit, BOLA guards, OIDC, realtime hub, HITL receipt adapter|
|`flora-tests/src/{contract,integration}`|12 ignored DB contract modules; 9 non-DB integration modules|
|`apps/frontend/src/{lib,routes}`|API/WS clients, rune stores, pt-BR i18n, components, `(app)`/`(auth)` route groups|
|`apps/frontend/tests/{unit,integration,e2e}`, `apps/frontend/playwright/`|Vitest projects, Playwright smoke, session minting and seed setup|
|`scripts/ci/`, `scripts/deploy/`|Authoritative merge-gate guard, deploy-contract guard, read-only live preflight|
|`specs/<NNN-slug>/`, `.specify/{assessments,validations,releases,bugs,memory}`|SDD lifecycle and dated append-only records|
|`docs/{governance,research,adr}`, `docs/PROGRESSO.md`|Decisions, runbooks, research notes, append-only progress ledger|

## Development Commands

Rust commands from the repo root; frontend commands from `apps/frontend`.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check bans licenses sources
cargo build --workspace && cargo test --workspace
cargo run -p flora-api
python3 scripts/ci/check_gate_integrity.py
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

- **Rust:** `snake_case`/`PascalCase`/`UPPER_SNAKE_CASE`; `thiserror::Error` in libraries, `anyhow` at process boundaries and in `AppState::new`; always `Result<T, E>`. `Uuid::now_v7()` for IDs, lowercase emails, SQLx `.bind().await.map_err(Error::from_sqlx)`. Migrations are append-only — a schema change also needs matching model, repository, contracts and gate floors.
- **Lints:** workspace denies `unsafe_code`, `missing_docs`, `missing_debug_implementations`, `unreachable_pub`, `unused_results`, `unused_qualifications`, `trivial_casts`, `trivial_numeric_casts`, `unused_extern_crates`, and clippy `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `allow_attributes`, `allow_attributes_without_reason`, `unreachable`, `fallible_impl_from`, `clone_on_ref_ptr`, `dbg_macro`, `use_self`, `wildcard_dependencies`, `multiple_crate_versions`; clippy `all`/`pedantic` denied, `nursery` warn, `print_stdout` warn. There is no `rustfmt.toml` or `clippy.toml`; use rustfmt defaults. Use narrow `#[expect(clippy::lint, reason = "...")]`, never a bare `#[allow]`.
- **Dependency injection:** `AppState` (`flora-api/src/state/app_state.rs`) exposes concrete `Arc<XService>` fields plus `Option<...>` capabilities (`search_service`, `messaging_service`, `valkey`, `oidc_transactions`, `realtime_hub`); trait objects are locals inside `AppState::new`, which returns `anyhow::Result<Self>`. Handlers receive `State<AppState>` and often build `Pg*Repository` from `state.db_pool`.
- **Layers:** `Pg<Domain>Repository` implements `<Domain>Repository` from `flora-core/src/traits/repository.rs`; services are `<Domain>Service`; route modules expose `create_<domain>_router()`; HITL uses the `HitlReceiptPort`/`HitlReceiptAdapter` seam.
- **Frontend:** Svelte 5 runes are forced by `vite.config.ts` — no `export let` or `on:click`; use runes, `onclick`, `cn()` from `$lib/utils`, `lucide-svelte`, strict TS props/returns. UI errors go through `backendErrorMessage()`/`apiErrorMessage()` (`$lib/i18n`), strings through `t['chave']`.
- **Evidence:** dated append-only notes; `[EV]` = observed, `[NV]` = not validated (remote/CI/production state), `[INF]` = inference. Corrections are new entries, never rewrites.
- **SDD/Git:** assess → specify/clarify/plan/checklist/tasks/analyze → implement → converge → R4 `validate.md` → R7 `release.md`. Conventional Commits (usually pt-BR), explicit `git add <file>` (never `.`/`-A`), no force-push; branches `feature/NNN-slug` or `username/task-description`. The constitution/README are stricter (`username/task-description`, one file per commit) — check the active rule before committing.
- **Governance:** green required checks allow autonomous merge to `dev`; `dev→main` promotion, release/tagging, branch protection/CODEOWNERS and secrets remain human/SE decisions. Deploy is automatic on push/merge to `dev` (staging) and `main` (production), with `workflow_dispatch` as backup.

## Important Files

|Path|Why it matters|
|---|---|
|`Cargo.toml`|Workspace members, edition 2024, Rust 1.98.1 pin, lint policy, six-manifest version lockstep|
|`flora-api/src/main.rs`, `flora-api/src/routes/mod.rs`|Startup chain and public/protected route map|
|`flora-api/src/extractors/auth.rs`, `flora-api/src/tenant.rs`|Bearer/JWT/session authority and BOLA guards|
|`flora-api/src/state/app_state.rs`, `flora-api/src/realtime.rs`|Service/capability wiring; best-effort realtime hub|
|`flora-core/src/error.rs`, `flora-core/src/config/mod.rs`|Canonical HTTP errors; eight-section `FLORA_*` loading/validation|
|`flora-core/src/rls.rs`, `flora-core/src/migrations/sql/20240818000001_init_schema.sql`|Tenant transaction GUC; base schema with PG18 `uuidv7()` defaults and RLS-enabled (no active policies) tables|
|`scripts/ci/check_gate_integrity.py`, `scripts/ci/check_deploy_workflows.py`|Authoritative merge-gate guard (dynamic floors) and deploy-contract guard for automatic workflows|
|`.github/workflows/ci.yml`, `.github/workflows/rust.yml`|Required contexts and exact 12 DB legs (106 contracts, HITL included)|
|`.specify/memory/constitution.md`, `docs/adr/`, `docs/governance/`|Governance authority; ADR-0003 merge rule; human-only boundary|
|`apps/frontend/src/lib/api/client.ts`, `apps/frontend/src/lib/i18n/pt-BR.ts`|API origin/auth/errors; canonical UI strings|
|`apps/frontend/vite.config.ts`, `apps/frontend/docker-entrypoint.sh`|Runes/Vitest config; runtime `config.js` generation|
|`apps/frontend/playwright.config.ts`, `apps/frontend/playwright/global-setup.ts`|E2E servers, retries/workers, session minting|
|`deny.toml`, `Dockerfile`, `docker-compose.yml`|Supply-chain policy, API image, local dependency profiles|

## Runtime/Tooling Preferences

- Rust 1.98.1, edition 2024, resolver 3; the pin lives in `Cargo.toml`, CI and Dockerfile (`rust:1.98.1-slim`) — there is no `rust-toolchain` file. PostgreSQL 18+ is mandatory. Compose profiles: default `postgres` (`postgres:18-alpine`, `127.0.0.1:5432`, database `flora`), `realtime` (Valkey 8), `search` (Meilisearch v1.12); no app services in Compose — run the API with `cargo run -p flora-api`.
- Frontend: Node 22 in Docker (`node:22-alpine`, `npm ci`, `engine-strict=true` in `.npmrc`); CI uses Bun (`bun install`). Both `bun.lock` and `package-lock.json` must stay in sync when dependencies change; there is no `engines`/`packageManager` field. Current majors: Svelte ^5.57.1, SvelteKit ^3.1.1, Vite ^8.0.16, Tailwind ^4.3.0, TypeScript ^6.0.3, Vitest ^4.1.8, Playwright ^1.60.0. No `svelte.config.*`; SvelteKit config lives in `vite.config.ts`.
- Frontend runtime config is injected at container start by `apps/frontend/docker-entrypoint.sh`: it writes `build/config.js` and `build/client/config.js` with `globalThis.__FLORA_CONFIG__ = { apiBaseUrl: $FLORA_API_BASE_URL, wsBaseUrl: null }`, removes stale precompressed copies and patches the adapter-node asset table before importing `build/index.js`.
- Required checks: `frontend-build` (`ci.yml`), `rust-build`, `db-tests`, `dependency-review` (`rust.yml`, PR-only). Advisory: `e2e-browser`, `supply-chain-vet`, OSV scan, branch-protection audit. Four Coolify deploy workflows (staging API/web, production API/web) are branch-guarded, tag images `:<env>` + `:${{ github.sha }}`, fail closed on missing webhooks, use `cancel-in-progress: false`, and keep `workflow_dispatch` as backup.
- Release tags `vX.Y.Z` assert all six Rust manifests share the same version; the release workflow generates/validates a CycloneDX SBOM and publishes a draft. No root `verify.sh`, no nextest config, no pytest suite and no percentage coverage tool.
- `cargo deny check bans licenses sources` uses `deny.toml`: AGPL/MIT/Apache/BSD/ISC/MPL/Unlicense/CC0/Zlib/Unicode allowed, multiple versions warn, crates.io only.

## Testing & QA

- Rust unit tests live in `#[cfg(test)]` modules across crates; `flora-core/tests/models.rs` aggregates model tests. DB contracts live in `flora-tests/src/contract/*.rs` (12 modules), are `#[ignore = "requires Postgres; ..."]`, named `db_<action>_<result>`, and run with `-- --ignored --test-threads=1` with both `FLORA_DATABASE__POSTGRES_URL` and `DATABASE_URL` set. Non-DB integration modules: 9 in `flora-tests/src/integration/`.
- `check_gate_integrity.py` is the authoritative oracle: it runs `cargo test -p flora-tests -- --ignored --list` and matches `run_leg <label> <filter> <floor>` entries in `rust.yml` by prefix. Current legs: auth 25, messaging 11, dms 5, websocket 9, search 8, notifications 6, files 8, tasks 9, workspace 3, rbac 6, bootstrap 13, hitl 3 (106 total). Adding/removing an ignored test requires updating both the workflow and the script's floors.
- Frontend: Vitest 4 with `expect.requireAssertions: true`; `server` (node; the only required project) and `client` (headless Chromium via `@vitest/browser-playwright`; not required). Commands: `bun run test:unit -- --run`; required CI runs `--project server`.
- Playwright E2E applies `dev-seed.sql` and `scripts/dev-smoke-session.sql`, mints browser auth with `flora-mint-session --features dev-mint`, and validates the token against `GET /api/v1/organizations`. `retries: 0` and `workers: 1` because `select-organization` revokes the injected `jti` and rotates the session. Default origins are `127.0.0.1:3000` (API) and `127.0.0.1:4173` (web).
- Axe-core WCAG 2.2 AA scans cover 16 audit points in `seed-flow.e2e.ts`; `summarizeWcagAudit` pushes `wcag-axe` annotations and `expect(findings).toEqual([])` makes violations fail the smoke. The `e2e-browser` CI job is advisory.
- Test patterns: `#[tokio::test]` + ignored DB contracts using real Postgres and `db_state()`/unique fixtures; `proptest!` in models/config; bootstrap contracts create unique temporary databases. OIDC tests use the local `flora-tests/src/oidc_mock.rs` (Ed25519 JWKS) and an inline fixture in `flora-api/src/oidc.rs`. No coverage threshold is configured.
- QA is contractual: required checks green, DB floors satisfied, evidence pasted into R4 `validate.md`, then R7 `release.md` with SemVer/changelog/rollback. Green local checks never prove remote/CI/deploy status.
