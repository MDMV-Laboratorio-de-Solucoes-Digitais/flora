# Repository Guidelines

Flora is an AGPL-3.0-or-later, self-hostable corporate suite: Rust/Axum on PostgreSQL 18 plus one canonical SvelteKit 3 / Svelte 5 frontend in `apps/frontend`. Target: lean single-VPS "Seed" scaling to Sprout → Grove → Forest on the same stack. UI copy is pt-BR (`apps/frontend/src/lib/i18n/pt-BR.ts`); English only for technical terms (OIDC, JWT, API, slug).

Run commands from the repo root (frontend from `apps/frontend`). Workspace-root `src/main.rs` is a `"Hello, world!"` placeholder — the real API entry point is `flora-api/src/main.rs`.

## Architecture traps

Workspace crates (edition 2024, resolver 3, Rust 1.98.1 pinned in `Cargo.toml`/`rust.yml`/`Dockerfile`, no `rust-toolchain` file):

- `flora-core` — config, SQLx pool/migrations, errors, models, `Pg*Repository`, trait seams, services, storage, JWT/PKCE helpers, tenant RLS transaction (`rls.rs`).
- `flora-api` — HTTP surface, auth extractors, tenant guards, OIDC, realtime hub, `AppState` DI, HITL adapter.
- `flora-messaging` / `flora-search` — optional Valkey / Meilisearch capabilities (Meilisearch dormant in Seed; search answers from Postgres FTS).
- `flora-tests` — DB contracts + non-DB integration tests + local Ed25519 OIDC mock.
- Root `flora` — placeholder binary only.

**Startup** (`flora-api/src/main.rs`): `tracing_subscriber` → `Config::load()` + `validate()` → `create_pool()` → `ensure_runtime_role_bypasses_rls()` (**fails closed** if the pool role would be subject to FORCE RLS; see ADR-0006 below) → `run_migrations()` (`sqlx::migrate!("./src/migrations/sql")`) → `AppState::new()` → `TcpListener::bind()` → `axum::serve(..., into_make_service_with_connect_info::<SocketAddr>())`.

**Request path**: handlers take `State<AppState>` + `AuthExtractor`, call `auth.require_org()` and `tenant::ensure_*_in_org()` / `*_in_tx` guards, then use an `Arc<XService>` or a `PgXRepository` built from `state.db_pool`; SQLx results are `flora_core::Result<T>` mapped via `.map_err(Error::from_sqlx)`. Auth is **per-handler via extractors, not router middleware** — every new protected handler must add it.

**Routes are not 1:1 with modules**: `org.rs` → `/api/v1/organizations`, `rbac.rs` → `/api/v1/roles`, `bootstrap.rs` mounted at `/api/v1` serves `/bootstrap` + `/bootstrap/status`, `websocket.rs` serves both `/ws` and `/api/v1/ws`. Unauthenticated: `/health`, `/health/ready` (DB `SELECT 1`, 503 on failure), `/health/live`, `/metrics`, `/llms.txt`, `GET /api/v1/auth/login`, `POST /api/v1/auth/password/login`, `GET /api/v1/auth/callback`, `POST /api/v1/auth/refresh`, `GET /api/v1/bootstrap/status`. `POST /api/v1/bootstrap` is the one-shot first-seed endpoint.

**Tenant authority**

- Organization comes from the verified DB session (`jti` rechecked per request), never a trusted header. `require_org()` returns the session org; path/body org ids are compared against it before becoming a tenant GUC. `OrgContext`/WS also prove membership.
- `x-workspace-id` is a lenient selector (invalid UUID ignored) but must still pass `ensure_workspace_in_org`; a missing/cross-org workspace fails as `Error::Validation` (**422, not 403**). `X-Organization-ID` is CORS-allowed for legacy compat only — **not an authorization input**.
- `organizations.idp_org_id` (UNIQUE partial index, nullable) maps IdP org → Flora tenant; it is a selector, not proof. When `FLORA_OIDC__IDP_ORG_CLAIM` names the ID-token claim, a verified claim resolving to a mapped org **with DB membership** issues an org-scoped session directly at callback (spec 209); absent/unmapped/non-member keeps the nil pre-selection session.
- RLS is enabled **and forced** on 14 tenant tables: a permissive `flora_authenticated_access USING (true)` base ANDed with RESTRICTIVE `flora_tenant_isolation` keyed on the transaction-local GUC `app.current_organization_id` (`NULLIF(current_setting(..., true), '')::uuid`, fail-closed). `flora-core/src/rls.rs` (`begin_tenant`/`TenantTx`, `set_config(..., true)` as first statement) is the **only sanctioned GUC writer**. App role `flora_app` is `NOBYPASSRLS` (`scripts/db/bootstrap_tenant_roles.sql`, password from vault, never versioned).
- The runtime pool still connects as superuser **by default**, so application `WHERE organization_id = ?` remains the primary filter. The ADR-0006 step-2 switch is implemented opt-in (spec 214): set `FLORA_DATABASE__MIGRATION_URL` to a privileged URL (migrations run there, pool closed after startup) and point `DATABASE_URL` at `flora_app`; startup then fails closed unless all 14 secdef functions (7 lookups + 2 session revocations + 2 password-change + 3 bootstrap functions from spec 221) are owned by `flora_secdef`, and a non-bypass pool without `MIGRATION_URL` never starts. The operational flip itself (bootstrap + envs per environment, canary, rollback) is documented in the `scripts/db/bootstrap_tenant_roles.sql` header and remains an operator/SE-gated act.

**Identity**: OIDC PKCE S256 + verified ID token/JWKS + DB-backed sessions; JWT signature/expiry alone is never sufficient. Local Argon2id password login is a bootstrap/recovery fallback. `FLORA_BOOTSTRAP__ADMIN_EMAIL` + `__ADMIN_PASSWORD` together overwrite that admin's password hash on **every** startup — remove both after recovery. The `*` wildcard selector **expired 2026-11-29 (ADR-0007) and is now rejected in config validation**; use an exact admin email.

**Realtime / search / side effects**

- `/ws`: `Origin` checked against the exact `FLORA_APP__CORS_ORIGINS` allowlist before auth (missing origin allowed; `null`/unparseable/unlisted denied). `Authorization: Bearer` wins over `?token=`; nil org rejected; DB session revalidated periodically and on messages. In-process `broadcast` hub (`HUB_CAPACITY = 256`) is best-effort — lagging clients recover via REST.
- `/api/v1/search` always answers from Postgres FTS (`source: "postgres"`); membership is checked inside the tenant transaction, query trimmed, empty query → empty results, `limit` default 20 capped at 50.
- Notifications, hub publish, and Valkey publish are best-effort and must never fail the primary write; search/messaging init degrades with warnings.

**Errors** (`flora-core/src/error.rs` is canonical): body `{"error": ..., "message": ...}` plus `field` on validation and `size`/`max` on file-too-large. `Error::from_sqlx` maps `23505` → `DuplicateEntry` (409), `23503` → `Database` (500), `RowNotFound` → `Database`. `ServiceUnavailable` renders a **sanitized** 503 (internal detail never leaks). Cross-org workspace selector → 422 (above); duplicate/invalid input → 409; missing org/workspace context → 400.

**Config**: exactly eight Figment sections — `app`, `hitl`, `bootstrap`, `database`, `oidc`, `storage`, `search`, `messaging`; env prefix `FLORA_`, nesting via `__` (e.g. `FLORA_DATABASE__POSTGRES_URL`). Only defaults + environment are merged — the `config/mod.rs` docstring claiming `.env`/YAML loading is stale. Unknown keys are ignored. CORS entries must be exact `scheme://host[:port]`; `*` rejected, credentials disabled. `FLORA_HITL__HMAC_SECRET` ≥32 chars when set; empty disables HITL. Client IP trusts forwarding headers only when `FLORA_APP__TRUSTED_PROXY_HOPS` counts the proxies in front (default 0 = peer-only, fail-closed).

**Rate limiting**: one in-process `RateLimiterState` per node — with Valkey it shares atomic `INCR`+`EXPIRE` counters (`ratelimit:*`) behind a 100 ms timeout and 5 s cooldown, else an in-memory sliding window pruned at `IN_MEMORY_PRUNE_THRESHOLD` (live buckets never evicted).

**Frontend**: runtime config resolves `globalThis.__FLORA_CONFIG__.apiBaseUrl` → `VITE_API_URL` → `http://localhost:3000` (`apps/frontend/src/lib/api/client.ts`); `docker-entrypoint.sh` regenerates `config.js` at container start — never assume a baked static config. UI errors go through `backendErrorMessage()`/`apiErrorMessage()` from `$lib/i18n`; never surface raw backend strings.

## Commands

Rust gate, in CI order (`.github/workflows/rust.yml` `rust-build`):

```bash
python3 scripts/ci/check_ci_path_policy.py
python3 scripts/ci/check_ci_canaries.py && python3 scripts/ci/check_ci_canaries.py --self-test
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check bans licenses sources
cargo build --workspace && cargo test --workspace
python3 scripts/ci/check_gate_integrity.py            # authoritative merge-gate oracle
python3 scripts/ci/check_gate_integrity.py --remote   # local-only extra: live branch protection (needs gh + network); CI runs without the flag
python3 scripts/ci/check_deploy_workflows.py && python3 scripts/ci/check_deploy_workflows.py --self-test
cargo run -p flora-api                                # local dev only, not a CI step
```

DB contracts need PostgreSQL 18 (`uuidv7()` in the init migration) and **both** env vars; a zero-match filtered `cargo test` still exits 0, hence the floors below:

```bash
docker compose up -d postgres                          # default profile: Postgres 18 only
docker compose --profile realtime up -d                # + Valkey (required by the ratelimit leg)
docker compose --profile search up -d                  # + Meilisearch
export FLORA_DATABASE__POSTGRES_URL='postgres://postgres:postgres@127.0.0.1:5432/flora'
export DATABASE_URL="$FLORA_DATABASE__POSTGRES_URL"
cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1
```

Load validation (spec 210): `scripts/load/README.md` — fail-closed k6 harness; real 2 vCPU/4 GB runs require an off-box generator and stay `[NV]` until executed on a Seed-class host.

Frontend (from `apps/frontend`; read its `AGENTS.md` for browser baseline, Bun-vs-npm lockfiles, pinned `modern-web-guidance` skill, telemetry opt-out):

```bash
bun install --frozen-lockfile && bun run check && bun run lint
bun run test:unit -- --run --project server   # only required CI project
bun run build
bun run test:e2e
```

## Conventions

- **Rust**: `thiserror::Error` in libraries, `anyhow` at process boundaries / `AppState::new`; always `Result<T, E>`. IDs via `Uuid::now_v7()`, lowercase emails. Workspace lints deny `unsafe_code`, `missing_docs`, `unwrap_used`, `expect_used`, `panic`, `todo`, fully `pedantic`, and `allow_attributes` — use narrow `#[expect(clippy::lint, reason = "...")]`, never bare `#[allow]`. No `rustfmt.toml`/`clippy.toml`. Migrations are append-only; a schema change also needs matching model, repository, contracts, and gate floors.
- **DI/layers**: `AppState` exposes concrete `Arc<XService>` fields plus optional capabilities (`search_service`, `messaging_service`, `valkey`, `oidc_transactions`, `realtime_hub`); trait objects are locals inside `AppState::new` (returns `anyhow::Result<Self>`). `Pg<Domain>Repository` implements `<Domain>Repository`; services are `<Domain>Service`; routes expose `create_<domain>_router()`.
- **Frontend**: Svelte 5 runes forced by `vite.config.ts` — no `export let`, no `on:click`; use runes, `onclick`, `cn()` from `$lib/utils`, `@lucide/svelte`, strict TS props/returns. Strings via `t['chave']`. **PRs that change UI/UX/design/interface must embed before/after screenshots in the PR body** (operator rule, cycle 218): capture from the real running app (pre-change build for "before" when the surface is new), version the PNGs under `.specify/validations/<slug>/captures/`, and embed them in the PR body via absolute raw URLs (`https://raw.githubusercontent.com/<owner>/<repo>/<head-branch>/<path>`) — never `blob/<branch>/…` URLs, which serve HTML and render as broken images (404s observed in #819, fixed in cycle 219); local-only `/tmp` evidence does not count.
- **SDD/Git**: assessment → research → `decision.md` (`Veredito: go`, R1) → `specs/NNN-slug/{spec,plan,tasks,checklist,analyze,converge}.md` → implement → `.specify/validations/NNN-slug/validate.md` (R4) → `.specify/releases/NNN-slug/release.md` (R7). Bugs: `.specify/bugs/<slug>/{assessment,fix,test}.md`; decisions: `docs/adr/000N-slug.md`. Conventional Commits (usually pt-BR), explicit `git add <file>` (never `.`/`-A`), one file per commit, no force-push; branches `feature/NNN-slug` or `username/task-description`.
- **Governance**: green required checks allow autonomous merge to `dev` (ADR-0003), oracle = `check_gate_integrity.py`. `dev→main`, releases/tags, protection/CODEOWNERS, secrets, and deploy credentials stay human/SE-gated. Never weaken a gate, floor, timeout, or protection to get green. Evidence is dated append-only: `[EV]` observed, `[NV]` not validated (remote/CI/prod), `[INF]` inference; corrections are new entries, never rewrites.

## Testing traps

- **Gate floors are dynamic**: the oracle runs `cargo test -p flora-tests -- --ignored --list` and matches each `run_leg <label> <filter> <floor>` in `rust.yml` against `FLOORS` in `scripts/ci/check_gate_integrity.py` (currently 15 legs / 162 contracts — re-derive, don't trust a copied number). Adding/removing an ignored test requires updating `rust.yml`, `FLOORS`, and the expected count, or the oracle fails.
- **DB contracts** (`flora-tests/src/contract/*.rs`, 15 modules): `#[ignore = "requires Postgres; ..."]`, run `--ignored --test-threads=1` with both env vars set. Most share the env DB with unique fixtures (`Uuid::now_v7()`, random emails/slugs/jtis); bootstrap contracts create/drop a fresh temporary database per test.
- **Non-DB integration** (9 modules: `cross_story, files, messaging, notifications, rbac, registration, search, tasks, workspace`) run under plain `cargo test`.
- **Required CI checks**: `frontend-build` (`ci.yml`), `rust-build`, `db-tests`, `dependency-review` (PR-only) in `rust.yml`. Advisory: `e2e-browser`, `supply-chain-vet` (cargo-vet), OSV scan, branch-protection audit. The four Coolify deploy workflows are branch-guarded and fail closed on missing webhooks (`workflow_dispatch` is the manual backup); `mirror-to-forgejo.yml` is not required.
- **Frontend tests**: Vitest `server` project (node) is the only required one (`expect.requireAssertions: true`); `client` (headless Chromium) is advisory. Playwright E2E (`tests/e2e/*.e2e.ts`) applies `dev-seed.sql` + `scripts/dev-smoke-session.sql`, mints auth with `flora-mint-session --features dev-mint`, validates against `GET /api/v1/organizations`; `retries: 0`, `workers: 1`, `forbidOnly` in CI because `select-organization` revokes the injected `jti`. Its web server runs `npm run build/preview` internally even under Bun. `seed-flow.e2e.ts` runs axe WCAG 2.2 AA and fails on any finding.
- No coverage threshold exists. Green local checks never prove remote/CI/deploy status — record remote state as `[NV]`.

## Pointers (non-obvious files)

- `.specify/memory/constitution.md`, `docs/adr/0003-*.md` — governance and the merge rule.
- `scripts/ci/check_gate_integrity.py`, `scripts/ci/check_deploy_workflows.py`, `scripts/deploy/check_endpoints.py` — merge-gate oracle, deploy-contract guard, read-only live preflight.
- `flora-core/src/{error,config/mod,rls}.rs`, `flora-core/src/migrations/sql/20240818000001_init_schema.sql`, `.../20261206000500_tenant_isolation_rls.sql`, `.../20261210000001_notes_tenant_isolation.sql` — errors, config, tenant GUC, PG18 `uuidv7()` schema, FORCE RLS (incl. the later notes table).
- `flora-api/src/{main,routes/mod,extractors/auth,tenant,state/app_state,realtime}.rs` — startup chain, route map, session authority, BOLA guards, DI wiring, hub.
- `apps/frontend/{vite.config.ts,docker-entrypoint.sh,playwright.config.ts,playwright/global-setup.ts,src/lib/api/client.ts}` + `apps/frontend/AGENTS.md` — runes/Vitest config, runtime `config.js` generation, E2E servers/session minting, API origin resolution; MWG pin and lockfile rules.
- Release tags `vX.Y.Z` assert via `cargo metadata` that all crates (inheriting the workspace version) share one version; the release workflow SBOMs and drafts. No root `verify.sh`, nextest, or coverage tool. `deny.toml` + `supply-chain/` hold the crates.io-only, license-allowlisted policy; both `bun.lock` and `package-lock.json` must stay in sync when frontend deps change.

## Consolidação 2026-12-12 (herança do checkout `dev@492bed37e0`)

Preserved from the local session that was consolidated into this tree (each item re-verified against the merged code):

- `flora-tests/src/holdout/` is `#[cfg(test)]`-gated; 9 of its 15 tests carry `#[ignore]` (DB-backed, run manually with `--ignored`) and none is a `FLOORS` leg (the floors track only the `contract::` filters in `rust.yml`) — don't add it to the DB floors.
- Editing `rust.yml` path filters or advisory `if:` conditions also requires syncing the versioned `shared` set in `scripts/ci/ci-path-policy.json`; required jobs must never gain a `changes` gate, an extra job/step `if:` (only PR-only `dependency-review` may have one), or `continue-on-error` — the canaries fail on exactly that.
- Focused tests: `bun run test:unit -- --run --project server tests/unit/jwt.test.ts` (single file) and `bun run test:e2e -- tests/e2e/seed-flow.e2e.ts` (single spec; Playwright boots API + web itself).
- Session minter lives at `flora-core/src/bin/flora-mint-session.rs` (`--features dev-mint`); `apps/frontend/playwright/global-setup.ts` builds it and `seed.setup.ts` runs it.
- No root lefthook: only `apps/frontend/lefthook.yml` (single svelte-check pre-commit hook, inert unless lefthook is installed).
- At consolidation time the `FLOORS` dict in `check_gate_integrity.py` summed **167**, not the 162 copied above — the dynamic oracle wins; always re-derive. (Specs 214/216/217 added one DB contract each: 170.)
