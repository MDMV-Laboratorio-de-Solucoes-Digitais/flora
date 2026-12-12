# Flora — agent notes

AGPL-3.0-or-later corporate suite: Rust/Axum API on PostgreSQL 18 + canonical
SvelteKit 3 / Svelte 5 frontend in `apps/frontend`. Read
`.specify/memory/constitution.md` first (it outranks this file) and
`apps/frontend/AGENTS.md` for frontend-only rules. Executable config/scripts
win over prose — e.g. `README.md` DB-leg counts are stale; trust
`.github/workflows/rust.yml` + `scripts/ci/check_gate_integrity.py`.

## Shape of the system

- Workspace (edition 2024, resolver 3, Rust 1.98.1): `flora-core` (config,
  pool/migrations, errors, models, `Pg*Repository`, traits, services, storage,
  JWT/PKCE, tenant RLS tx), `flora-api` (HTTP, extractors, tenant guards, OIDC,
  realtime hub, `AppState` DI, HITL adapter), `flora-messaging` (optional
  Valkey), `flora-search` (optional Meilisearch), `flora-tests`.
- Root `src/main.rs` is a placeholder (`Hello, world!`). Real entry:
  `flora-api/src/main.rs` — tracing → `Config::load()+validate()` →
  `create_pool()` → runtime-role RLS check → `run_migrations()` →
  `AppState::new()` → bind/`axum::serve(...into_make_service_with_connect_info)`.
- Auth is **per-handler via extractors, not router middleware**. Every new
  protected handler must take `AuthExtractor`/`OrgContext`/`UserContext`, call
  `require_org()`/`require_member_org()`, and pass `tenant::ensure_*_in_org(_in_tx)`
  guards before using any client-supplied id.
- Routes are not 1:1 with modules: `org.rs`→`/api/v1/organizations`,
  `rbac.rs`→`/api/v1/roles`, `bootstrap.rs` mounted at `/api/v1`,
  `websocket.rs` serves both `/ws` and `/api/v1/ws`. Unauthenticated:
  `/health` (Playwright waits on this bare path), `/health/{ready,live}`,
  `/metrics`, `/llms.txt`, `GET /api/v1/bootstrap/status`;
  auth entrypoints are login/password-login/callback/logout/refresh/
  select-organization (refresh still validates the current session).
  `POST /api/v1/bootstrap` is the one-shot first-seed endpoint.

## Tenant & auth traps (highest risk)

- Organization authority is the **verified DB session** (`jti` rechecked per
  request against Postgres), never a header. `X-Organization-ID` is CORS-allowed
  but not an authorization input. JWT signature/expiry alone is never sufficient.
- `x-workspace-id` is a lenient selector (invalid UUID silently ignored) that
  must still pass `ensure_workspace_in_org`; that guard fails closed as
  `Error::Validation` (**422**, not 403) and must not leak cross-org existence.
- Membership must be proven in DB before a tenant GUC is set
  (`ensure_session_member` / `*_in_tx` variants). `organizations.idp_org_id`
  (unique, nullable) is only a selector mapping IdP org → tenant: schema and
  repository are ready, OIDC-callback wiring is not — never treat it as proof.
- RLS is enabled **and forced** on 14 tenant tables with RESTRICTIVE
  `flora_tenant_isolation` policies on the transaction-local
  `app.current_organization_id` GUC (fail-closed `NULLIF(...,'')::uuid`).
  `flora-core/src/rls.rs` (`begin_tenant`/`TenantTx`, `set_config(...,true)`)
  is the only sanctioned GUC writer — never set it session-scoped or by hand.
- Runtime still connects as superuser/`BYPASSRLS` until the ADR-0006 switch to
  `flora_app` (`NOBYPASSRLS`, `scripts/db/bootstrap_tenant_roles.sql`); startup
  fails closed otherwise. So application-level `WHERE organization_id = ?`
  remains the primary filter today; RLS is defense-in-depth, not a substitute.
- Identity: OIDC PKCE S256 + verified ID token/JWKS + DB sessions. Argon2id
  password login is a gated bootstrap/recovery fallback
  (`FLORA_OIDC__LOCAL_PASSWORD_LOGIN_ENABLED`), not the normal path.
- Bootstrap recovery wildcard `FLORA_BOOTSTRAP__ADMIN_EMAIL=*`: one-shot
  (DB-consumed), targets earliest Admin/Owner in a non-system org, and expired
  **2026-11-29** (ADR-0007, date-enforced in config validation — after that
  date `*` is rejected at startup; use an exact e-mail). Remove both
  bootstrap env vars after recovery. Code wins over `.env.example` here.

## Config

- Exactly 8 Figment sections (`app hitl bootstrap database oidc storage search
  messaging`); env prefix `FLORA_`, nesting via `__`
  (`FLORA_DATABASE__POSTGRES_URL`). Only defaults + environment are merged.
- **No `.env` auto-loading** (module docstring claiming `.env`/YAML is stale):
  export vars into the process environment. Some defaults also read legacy flat
  vars (`DATABASE_URL`, `VALKEY_URL`, `MEILISEARCH_*`, `ZITADEL_*`,
  `FLORA_JWT_SECRET`, `STORAGE_*`) — DB tests need both `FLORA_DATABASE__POSTGRES_URL`
  and `DATABASE_URL` set to the same PG18 URL.
- CORS origins must be exact `scheme://host[:port]`; `*` is rejected at
  validation, credentials disabled. `FLORA_HITL__HMAC_SECRET` ≥32 chars when set;
  empty disables HITL. Unknown env keys are ignored.

## Seed profile: Postgres is authoritative

- Seed = Flora + PostgreSQL only. Valkey, Meilisearch, PGMQ, RustFS, OTLP are
  profile-gated Sprout/Grove options (ADR-0001) — never make Seed boot depend on them.
- `/api/v1/search` always answers from Postgres FTS (`source:"postgres"`,
  limit default 20 cap 50, empty query → empty); Meilisearch is dormant with no
  indexing hooks — enabling it changes nothing authoritative.
- Notifications, hub publish, and Valkey publish are best-effort and must never
  fail the primary write; the in-process hub (`HUB_CAPACITY=256`) losing events
  is recovered via REST. Search/messaging init degrades with warnings.
- Realtime `/ws`: `Origin` checked against the exact `FLORA_APP__CORS_ORIGINS`
  allowlist **before** auth (missing origin allowed; `null`/unparseable/unlisted
  denied); Bearer header first, then `?token=`; nil org rejected; DB session
  revalidated periodically and on messages.
- Rate limiting: one in-process limiter per node, sharing atomic Valkey
  `INCR+EXPIRE` counters when Valkey is connected (100 ms timeout, 5 s cooldown),
  else in-memory sliding window. Client IP trusts forwarding headers only when
  `FLORA_APP__TRUSTED_PROXY_HOPS` counts the proxies in front (default 0).

## Commands (repo root unless noted)

```bash
# Rust gate — exact CI order in rust-build. Before fmt it runs
# check_ci_path_policy.py, check_ci_canaries.py and check_ci_canaries.py
# --self-test; the gate-proof status is published only as the last step:
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check bans licenses sources
cargo build --workspace && cargo test --workspace
python3 scripts/ci/check_gate_integrity.py             # authoritative merge oracle
python3 scripts/ci/check_deploy_workflows.py
python3 scripts/ci/check_deploy_workflows.py --self-test
cargo run -p flora-api

docker compose up -d                                    # Postgres 18 only (default)
docker compose --profile realtime up -d                 # + Valkey
docker compose --profile search up -d                   # + Meilisearch
# No app services in Compose — run the API with cargo, the web via apps/frontend.
```

DB contracts (PostgreSQL 18 required — init migration uses `uuidv7()`):

```bash
export FLORA_DATABASE__POSTGRES_URL='postgres://postgres:postgres@127.0.0.1:5432/flora'
export DATABASE_URL="$FLORA_DATABASE__POSTGRES_URL"
cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1
# ratelimit leg additionally needs VALKEY_URL + a Valkey service (as in CI db-tests).
```

Frontend (from `apps/frontend`; CI uses Bun frozen, Docker uses npm — see below).
The required `frontend-build` job in `.github/workflows/ci.yml` runs exactly
`check → lint → test:unit --project server → build`:

```bash
bun install --frozen-lockfile
bun run check && bun run lint
bun run test:unit -- --run --project server   # only required Vitest project
bun run test:unit -- --run --project server tests/unit/jwt.test.ts  # single unit file
bun run build
bun run test:e2e                              # Playwright; needs PG + psql (below)
bun run test:e2e -- tests/e2e/seed-flow.e2e.ts  # single spec (boots API + web itself)
```

## Testing traps

- `cargo test --workspace` does **not** run the 15 ignored DB contract modules
  in `flora-tests/src/contract/` (9 non-DB integration modules do run), and a
  zero-match filtered run still exits 0 — hence the floors. Adding/removing an
  ignored test requires updating the `run_leg` floors in `.github/workflows/rust.yml`
  **and** `FLOORS` in `scripts/ci/check_gate_integrity.py` together; let that
  script's dynamic `--ignored --list` count be the oracle (15 legs, 156 total today).
  `flora-tests/src/holdout/` is different: `#[cfg(test)]`, 15 tests, not
  `#[ignore]`d and not a `FLOORS` leg — don't add it to the DB floors.
- Editing `rust.yml` path filters or advisory `if:` conditions also requires
  syncing the versioned `shared` set in `scripts/ci/ci-path-policy.json` and
  passing `check_ci_path_policy.py` + `check_ci_canaries.py --self-test`
  (both run before fmt in `rust-build`). Required jobs must never gain a
  `changes` gate, a job/step `if:` (only PR-only `dependency-review` may have
  one), or `continue-on-error` — the canaries and gate oracle fail on exactly
  that; advisory jobs (`e2e-browser`, `supply-chain-vet`) are the only
  path-gated ones.
- DB contracts share the env DB with unique fixtures (`Uuid::now_v7()`, random
  emails/slugs/jtis); bootstrap contracts create/drop a fresh temp DB per test.
- Frontend: Vitest `expect.requireAssertions` is on; `server` (node) is the
  required CI project, `client` (headless Chromium) is advisory. Playwright
  (`tests/e2e/*.e2e.ts`): `seed.setup.ts` applies `dev-seed.sql` +
  `scripts/dev-smoke-session.sql` via `psql` and mints auth with the
  `dev-mint`-gated `flora-core/src/bin/flora-mint-session.rs` CLI
  (`cargo build -p flora-core --bin flora-mint-session --features dev-mint`;
  `playwright/global-setup.ts` builds it, `seed.setup.ts` runs it), validated
  against `GET /api/v1/organizations`. `playwright.config.ts` boots the API via
  `cargo run -q -p flora-api` and the web via **`npm` run build/preview**
  (not Bun) on `127.0.0.1:4173`. Keep `retries: 0, workers: 1` —
  `select-organization` revokes the injected `jti` and rotates the session.
  `seed-flow.e2e.ts` runs axe WCAG 2.2 AA and fails on any finding. E2E CI is advisory.
- No root `verify.sh`, root lefthook, or nextest config in this repo (only
  `apps/frontend/lefthook.yml` — a single svelte-check pre-commit hook, inert
  unless lefthook is installed); no coverage threshold.

## Code conventions (non-default parts)

- Lints are workspace-denied (see root `Cargo.toml`): `unsafe_code`,
  `missing_docs`, `unwrap_used`, `expect_used`, `panic`, `todo`,
  `allow_attributes`, clippy `all`+`pedantic` deny / `nursery` warn. Use narrow
  `#[expect(clippy::lint, reason = "...")]` (test modules scope `expect_used`
  the same way); never a bare `#[allow]`. No `rustfmt.toml`/`clippy.toml`.
- Libraries use `thiserror`, process boundaries/`AppState::new` use `anyhow`;
  always `Result<T,E>`. IDs via `Uuid::now_v7()`, emails lowercased, SQLx calls
  end `.bind(...).await.map_err(Error::from_sqlx)`.
- Errors: canonical `flora_core::Error` → `{"error","message"}` (+`field` on
  validation, `size`/`max` on file-too-large). Read `flora-core/src/error.rs`
  for the status mapping instead of inventing codes (`from_sqlx`: 23505→duplicate,
  23503/RowNotFound→database).
- Migrations are append-only; a schema change also needs matching model,
  repository, DB contracts, and gate floors. Tenant writes go through
  `begin_tenant`/`TenantTx` (`*_in_tx` repository methods share the connection/GUC).
- Layers: `Pg<Domain>Repository` implements `<Domain>Repository`; services are
  `<Domain>Service` exposed as concrete `Arc<XService>` on `AppState` (trait
  objects stay local to `AppState::new`); routes expose `create_<domain>_router()`.
- Frontend: Svelte 5 runes are forced by `apps/frontend/vite.config.ts` — no
  `export let`/`on:click`; use `onclick`, `cn()` from `$lib/utils`,
  `@lucide/svelte`, strict TS props/returns. UI copy is pt-BR via `t['chave']`
  (`$lib/i18n/pt-BR.ts`, English only for technical terms); surface errors via
  `backendErrorMessage()`/`apiErrorMessage()` from `$lib/i18n`, never raw backend text.

## Toolchain & runtime quirks

- Rust 1.98.1 / edition 2024 / resolver 3, pinned redundantly in root
  `Cargo.toml` (`package.rust-version`), CI, and `Dockerfile`; there is **no**
  `rust-toolchain` file. All six manifests use `version.workspace = true` —
  bump only `workspace.package.version`; the release workflow asserts lockstep.
- Frontend: Bun in CI (`oven-sh/setup-bun`, floating `latest`,
  `bun install --frozen-lockfile`) but `npm ci` on `node:22-alpine` in Docker
  (`engine-strict=true`); `engines.node >=22.20.0`. Both `bun.lock` and
  `package-lock.json` are tracked — regenerate both from the same `package.json`
  on any dependency change. SvelteKit config lives in `vite.config.ts`
  (no `svelte.config.*`). Read `apps/frontend/AGENTS.md` for the
  `baseline widely available` browser floor and the vendored
  `modern-web-guidance` skill pin/telemetry rules — never use `@latest` forms.
- Runtime config is injected, not baked: `apps/frontend/docker-entrypoint.sh`
  renders `config.js` (both build locations) from `FLORA_API_BASE_URL` at
  container start, drops stale `.br/.gz` variants, and patches the adapter-node
  asset table in the same process before importing `build/index.js`. Client
  resolution: `globalThis.__FLORA_CONFIG__.apiBaseUrl` → `VITE_API_URL` → `http://localhost:3000`.
- Supply chain: `cargo deny check bans licenses sources` per `deny.toml`
  (crates.io only); `cargo-vet` data in `supply-chain/` is an advisory CI gate.
- Required checks: `frontend-build`, `rust-build`, `db-tests`, `dependency-review`
  (PR-only). Advisory: `e2e-browser`, `supply-chain-vet`. The four Coolify deploy
  workflows are branch-guarded, fail-closed on missing webhooks, and require an
  exact gate-proof step — run `check_deploy_workflows.py` before editing them.

## Git, SDD, evidence

- TDD + Spec-Driven Development per `.specify/memory/constitution.md`:
  intake → research → `decision.md` (`Veredito: go`) → `specs/NNN-slug/` →
  implement → `.specify/validations/NNN-slug/validate.md` → release record.
  Bugs: `.specify/bugs/<slug>/`; decisions: `docs/adr/000N-slug.md`.
- Conventional Commits (usually pt-BR), **one file per commit**, explicit
  `git add <file>` (never `.`/`-A`), no force-push; branch `username/task-description`.
- Green required checks + gate oracle = autonomous merge to `dev` allowed
  (ADR-0003). `dev→main` promotion, releases/tags, branch protection, secrets,
  and deploy credentials stay human/SE-gated. Never weaken a gate, floor,
  timeout, or protection to get green.
- Evidence is append-only and dated: `[EV]` observed, `[NV]` not validated
  (remote/CI/production), `[INF]` inference. Corrections are new entries, never
  rewrites. A green local run never proves remote state — record it `[NV]`.
