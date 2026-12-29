# Repository Guidelines

Flora: AGPL-3.0-or-later self-hostable corporate suite — Rust/Axum on PostgreSQL 18, one canonical SvelteKit/Svelte 5 frontend in `apps/frontend`. Single-VPS "Seed" target scaling to Sprout → Grove → Forest on the same stack. UI copy is pt-BR (`apps/frontend/src/lib/i18n/pt-BR.ts`); English only for technical terms (OIDC, JWT, API, slug).

Run commands from the repo root (frontend from `apps/frontend`). Root `src/main.rs` is a `"Hello, world!"` placeholder — the real API entry point is `flora-api/src/main.rs`.

## Layout traps

Workspace crates (edition 2024, resolver 3, Rust 1.98.1 in `Cargo.toml`/`rust.yml`/`Dockerfile`, no `rust-toolchain` file):

- `flora-core` — config, SQLx pool/migrations, errors, models, `Pg*Repository`, trait seams, services, storage, JWT/PKCE helpers, tenant RLS transaction (`rls.rs`).
- `flora-api` — HTTP surface, auth extractors, tenant guards, OIDC, realtime hub, `AppState` DI, HITL adapter.
- `flora-messaging` / `flora-search` — optional Valkey / Meilisearch capabilities (Meilisearch dormant in Seed; search answers from Postgres FTS).
- `flora-tests` — DB contracts + non-DB integration tests + local Ed25519 OIDC mock. Root `flora` — placeholder binary only.

**Request path**: handlers take `State<AppState>` + `AuthExtractor`, call `auth.require_org()` and `tenant::ensure_*_in_org()` / `*_in_tx` guards, then use an `Arc<XService>` or a `PgXRepository` from `state.db_pool`; SQLx results are `flora_core::Result<T>` via `.map_err(Error::from_sqlx)`. Auth is **per-handler via extractors, not router middleware** — every new protected handler must add it. Read `flora-api/src/routes/mod.rs` for the route map (routes are not 1:1 with modules: `rbac.rs` → `/api/v1/roles`, `bootstrap.rs` mounted at `/api/v1`, `websocket.rs` serves both `/ws` and `/api/v1/ws`).

**Startup fail-closed** (`flora-api/src/main.rs`): the pool role is probed (`runtime_role_bypasses_rls`, then `ensure_runtime_role_ready` after migrations). A non-bypass pool without `FLORA_DATABASE__MIGRATION_URL` never starts; with it, migrations run on that privileged pool (closed after startup) and the non-bypass pool serves only if all 16 SECURITY DEFINER functions (8 lookups + 2 session revocations + 2 password-hash writes + 2 bootstrap + 2 OIDC user writes) are owned by `flora_secdef`; the expected names and count are hardcoded in `flora-api/src/main.rs` (`ready == 16`), so a new SECURITY DEFINER function must update that check. The operational flip to `flora_app` (bootstrap + envs, canary, rollback) is in the `scripts/db/bootstrap_tenant_roles.sql` header and stays operator/SE-gated (ADR-0006).

## Tenant authority

- Organization comes from the verified DB session (`jti` rechecked per request), never a trusted header. `require_org()` returns the session org; path/body org ids are compared against it before becoming a tenant GUC.
- `x-workspace-id` is a lenient selector (invalid UUID ignored) but must pass `ensure_workspace_in_org`; missing/cross-org workspace fails as `Error::Validation` (**422, not 403**). `X-Organization-ID` is CORS-allowed for legacy compat only — **not an authorization input**.
- `organizations.idp_org_id` (UNIQUE partial index, nullable) maps IdP org → Flora tenant; it is a selector, not proof. With `FLORA_OIDC__IDP_ORG_CLAIM` set, a verified claim resolving to a mapped org **with DB membership** issues an org-scoped session at callback (spec 209); otherwise the nil pre-selection session stands.
- RLS is enabled **and forced** on 14 tenant tables (11 via the loop in `20261206000500_tenant_isolation_rls.sql` + `organizations`/`users` + later `notes`): permissive `flora_authenticated_access USING (true)` ANDed with RESTRICTIVE `flora_tenant_isolation` keyed on the transaction-local GUC `app.current_organization_id` (fail-closed when unset/empty). `flora-core/src/rls.rs` (`begin_tenant`/`TenantTx`, `set_config(..., true)` first) is the **only sanctioned GUC writer**. App role `flora_app` is `NOBYPASSRLS` (password from vault, never versioned).
- The runtime pool connects as superuser **by default**, so application `WHERE organization_id = ?` remains the primary filter; RLS is defense in depth until the opt-in ADR-0006 step-2 switch above.

## Identity, errors, config

- OIDC PKCE S256 + verified ID token/JWKS + DB-backed sessions; JWT signature/expiry alone is never sufficient. Local Argon2id password login is a bootstrap/recovery fallback. `FLORA_BOOTSTRAP__ADMIN_EMAIL` + `__ADMIN_PASSWORD` together overwrite that admin's password hash on **every** startup — remove both after recovery. The `*` wildcard selector **expired 2026-11-29 (ADR-0007) and is rejected in config validation**; use an exact admin email.
- Errors (`flora-core/src/error.rs`): body `{"error": ..., "message": ...}` plus `field` on validation, `size`/`max` on file-too-large. `from_sqlx` maps `23505` → `DuplicateEntry` (409), `23503`/`RowNotFound` → `Database` (500). `ServiceUnavailable` renders a **sanitized** 503 — internal detail never leaks.
- Config: exactly eight Figment sections — `app`, `hitl`, `bootstrap`, `database`, `oidc`, `storage`, `search`, `messaging`; env prefix `FLORA_`, nesting via `__` (e.g. `FLORA_DATABASE__POSTGRES_URL`). Only defaults + environment are merged — the `config/mod.rs` docstring claiming `.env`/YAML loading is stale. Unknown keys are ignored. CORS entries must be exact `scheme://host[:port]`; `*` rejected, credentials allowed only for those exact origins (`allow_credentials(true)`, required by the HttpOnly OIDC state cookie). `FLORA_HITL__HMAC_SECRET` ≥32 chars when set; empty disables HITL. Client IP trusts forwarding headers only when `FLORA_APP__TRUSTED_PROXY_HOPS` counts the proxies in front (default 0 = peer-only, fail-closed).
- Realtime/search/side effects are best-effort and must never fail the primary write: `/ws` checks `Origin` against the exact CORS allowlist before auth (missing origin allowed; `null`/unparseable/unlisted denied), Bearer beats `?token=`, in-process broadcast hub (`HUB_CAPACITY = 256`) — lagging clients recover via REST. `/api/v1/search` always answers from Postgres FTS (`source: "postgres"`, `limit` default 20 capped at 50). Rate limiting is one in-process state per node, sharing atomic Valkey counters (`ratelimit:*`, 100 ms timeout, 5 s cooldown) when Valkey is present.

## Commands

Rust gate, in CI order (`.github/workflows/rust.yml` `rust-build`):

```bash
python3 scripts/ci/check_ci_path_policy.py
python3 scripts/ci/check_ci_canaries.py && python3 scripts/ci/check_ci_canaries.py --self-test
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check bans licenses sources
cargo build --workspace && cargo test --workspace
python3 scripts/ci/check_gate_integrity.py             # authoritative merge-gate oracle
python3 scripts/ci/check_gate_integrity.py --remote    # local-only: live branch protection (gh + network)
python3 scripts/ci/check_deploy_workflows.py && python3 scripts/ci/check_deploy_workflows.py --self-test
cargo run -p flora-api                                 # local dev only, not a CI step
```

DB contracts need PostgreSQL 18 (`uuidv7()` in the init migration), **both** env vars, and Valkey for the ratelimit leg; a zero-match filtered `cargo test` still exits 0, hence the floors:

```bash
docker compose up -d postgres                          # default profile: Postgres 18 only
docker compose --profile realtime up -d                # + Valkey (ratelimit leg)
docker compose --profile search up -d                  # + Meilisearch
export FLORA_DATABASE__POSTGRES_URL='postgres://postgres:postgres@127.0.0.1:5432/flora'
export DATABASE_URL="$FLORA_DATABASE__POSTGRES_URL"
export VALKEY_URL='redis://localhost:6379'             # ratelimit leg only
cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1
```

Frontend (from `apps/frontend`; also read its `AGENTS.md` — browser baseline, Bun-vs-npm lockfiles, pinned `modern-web-guidance` skill, telemetry opt-out):

```bash
bun install --frozen-lockfile && bun run check && bun run lint
bun run test:unit -- --run --project server tests/unit/jwt.test.ts   # single file; server is the only required project
bun run build
bun run test:e2e -- tests/e2e/seed-flow.e2e.ts                       # single spec; Playwright boots API + web itself
```

Load validation (spec 210): `scripts/load/README.md` — fail-closed k6 harness; real 2 vCPU/4 GB runs require an off-box generator and stay `[NV]` until executed on a Seed-class host.

## Conventions

- **Rust**: `thiserror::Error` in libraries, `anyhow` at process boundaries / `AppState::new`; always `Result<T, E>`. IDs via `Uuid::now_v7()`, lowercase emails. Workspace lints deny `unsafe_code`, `missing_docs`, `unwrap_used`, `expect_used`, `panic`, `todo`, fully `pedantic`, and `allow_attributes` — use narrow `#[expect(clippy::lint, reason = "...")]`, never bare `#[allow]`. No `rustfmt.toml`/`clippy.toml`. Migrations are append-only; a schema change also needs matching model, repository, contracts, and gate floors.
- **DI/layers**: `AppState` exposes concrete `Arc<XService>` fields plus optional capabilities (`search_service`, `messaging_service`, `valkey`, `oidc_transactions`, `realtime_hub`); trait objects are locals inside `AppState::new` (returns `anyhow::Result<Self>`). `Pg<Domain>Repository` implements `<Domain>Repository`; services are `<Domain>Service`; routes expose `create_<domain>_router()`.
- **Frontend**: Svelte 5 runes forced by `vite.config.ts` — no `export let`, no `on:click`; use runes, `onclick`, `cn()` from `$lib/utils`, `@lucide/svelte`, strict TS props/returns. Strings via `t['chave']`. Runtime config resolves `globalThis.__FLORA_CONFIG__.apiBaseUrl` → `VITE_API_URL` → `http://localhost:3000` (`src/lib/api/client.ts`); `docker-entrypoint.sh` regenerates `config.js` at container start — never assume a baked static config. UI errors go through `backendErrorMessage()`/`apiErrorMessage()` from `$lib/i18n`; never surface raw backend strings. When frontend deps change, `bun.lock` and `package-lock.json` must stay in sync (Docker uses `npm ci`).
- **UI-change PRs must embed before/after screenshots in the PR body** (operator rule, cycle 218): capture from the real running app (pre-change build for "before" when the surface is new), version curated PNGs under `.specify/validations/<slug>/screenshots/` (`.gitignore` keeps `captures/` runtime-only), embed via absolute raw URLs (`https://raw.githubusercontent.com/<owner>/<repo>/<head-branch>/<path>`) — never `blob/<branch>/…` URLs (they serve HTML and render broken; #819). Local-only `/tmp` evidence does not count.
- **SDD/Git**: assessment → research → `decision.md` (`Veredito: go`, R1) → `specs/NNN-slug/{spec,plan,tasks,checklist,analyze,converge}.md` → implement → `.specify/validations/NNN-slug/validate.md` (R4) → `.specify/releases/NNN-slug/release.md` (R7). Bugs: `.specify/bugs/<slug>/{assessment,fix,test}.md`; decisions: `docs/adr/000N-slug.md`. Conventional Commits (usually pt-BR), explicit `git add <file>` (never `.`/`-A`), one file per commit, no force-push; branches `feature/NNN-slug` or `username/task-description`.
- **Governance**: green required checks allow autonomous merge to `dev` (ADR-0003), oracle = `check_gate_integrity.py`. `dev→main`, releases/tags, protection/CODEOWNERS, secrets, and deploy credentials stay human/SE-gated. Never weaken a gate, floor, timeout, or protection to get green. Evidence is dated append-only: `[EV]` observed, `[NV]` not validated (remote/CI/prod), `[INF]` inference; corrections are new entries, never rewrites. Green local checks never prove remote/CI/deploy status — record remote state as `[NV]`. No coverage threshold exists.

## Testing traps

- **Gate floors are dynamic — re-derive, don't trust any copied number**: the oracle runs `cargo test -p flora-tests -- --ignored --list` and matches each `run_leg <label> <filter> <floor>` in `rust.yml` against `FLOORS` in `scripts/ci/check_gate_integrity.py`. Adding/removing an ignored test requires updating `rust.yml`, `FLOORS`, and the expected count in the oracle, or it fails.
- **Editing `rust.yml` path filters or advisory `if:` conditions** also requires syncing the versioned `shared` set in `scripts/ci/ci-path-policy.json`; required jobs must never gain a `changes` gate, an extra job/step `if:` (only PR-only `dependency-review` may have one), or `continue-on-error` — the canaries fail on exactly that.
- **DB contracts** (`flora-tests/src/contract/*.rs`, 15 modules): `#[ignore = "requires Postgres; ..."]`, run `--ignored --test-threads=1` with both env vars. Most share the env DB with unique fixtures (`Uuid::now_v7()`, random emails/slugs/jtis); bootstrap contracts create/drop a fresh temporary database per test.
- **`flora-tests/src/holdout/`** is `#[cfg(test)]`-gated; 9 of its 15 tests carry `#[ignore]` (DB-backed, run manually with `--ignored`) and none is a `FLOORS` leg (floors track only the `contract::` filters) — don't add it to the DB floors.
- **Non-DB integration** (9 modules: `cross_story, files, messaging, notifications, rbac, registration, search, tasks, workspace`) run under plain `cargo test`.
- **Required contexts are the aggregators** (spec 227, `scripts/ci/branch_protection_switch.py`): `rust-gate` (`rust.yml` fans in `rust-build`, `db-tests`, PR-only `dependency-review`) and `ci-gate` (`ci.yml` fans in `frontend-build`) on `dev` and `main`. Advisory: `e2e-browser`, `supply-chain-vet` (cargo-vet), OSV scan, branch-protection audit. The four Coolify deploy workflows are branch-guarded and fail closed on missing webhooks (`workflow_dispatch` is the manual backup); `mirror-to-forgejo.yml` is not required.
- **Frontend tests**: Vitest `server` project (node) is the only required one (`expect.requireAssertions: true`); `client` (headless Chromium) is advisory. Playwright E2E (`tests/e2e/*.e2e.ts`) applies `dev-seed.sql` + `scripts/dev-smoke-session.sql`, mints auth with `flora-mint-session --features dev-mint` (bin at `flora-core/src/bin/flora-mint-session.rs`, built by `playwright/global-setup.ts`), and validates against `GET /api/v1/organizations`; `retries: 0`, `workers: 1`, `forbidOnly` in CI because `select-organization` revokes the injected `jti`. Its web server runs `npm run build/preview` internally even under Bun. `seed-flow.e2e.ts` runs axe WCAG 2.2 AA and fails on any finding.
- No root lefthook: only `apps/frontend/lefthook.yml` (single svelte-check pre-commit hook, inert unless lefthook is installed).

## Pointers (non-obvious files)

- `.specify/memory/constitution.md`, `docs/adr/0003-*.md` — governance and the merge rule.
- `scripts/ci/check_gate_integrity.py`, `scripts/ci/check_deploy_workflows.py`, `scripts/deploy/check_endpoints.py` — merge-gate oracle, deploy-contract guard, read-only live preflight. `deny.toml` + `supply-chain/` hold the crates.io-only, license-allowlisted policy.
- `flora-core/src/{error,config/mod,rls}.rs` — errors, config, tenant GUC. Migrations in `flora-core/src/migrations/sql/` (PG18 `uuidv7()` init schema; FORCE RLS in `20261206000500_…` + `20261210000001_notes_…`).
- `flora-api/src/{main,routes/mod,extractors/auth,tenant,state/app_state,realtime}.rs` — startup chain, route map, session authority, BOLA guards, DI wiring, hub.
- `apps/frontend/{vite.config.ts,docker-entrypoint.sh,playwright.config.ts,playwright/global-setup.ts,src/lib/api/client.ts}` + `apps/frontend/AGENTS.md` — runes/Vitest config, runtime `config.js` generation, E2E servers/session minting, API origin resolution; MWG pin and lockfile rules.
- Release tags `vX.Y.Z` assert via `cargo metadata` that all crates (inheriting the workspace version) share one version; the release workflow SBOMs and drafts. No root `verify.sh`, nextest, or coverage tool.
