# Test roadmap — 215 authenticated E2E local run

Scope: checklist item (4) remainder — authenticated Playwright E2E on the definitive
heads (`ea9180c7c6`, `e673d305eb`, via remote CI; local venue attempted separately,
see evidence.md) + this evidence branch (docs-only delta on `dev@e9307cde96`).
Venue: headless Chromium (Playwright `chromium` project), API and web booted by
`playwright.config.ts` webServers (API `cargo run -q -p flora-api`, web
`npm run build && npm run preview` on 127.0.0.1:4173), disposable PostgreSQL 18.7
(container `flora-e2e-215-pg`, tmpfs, host port 55432 via `PGPORT` for the seed
`psql` calls). No production/staging system is touched.

| # | Step | Expected | Automatable |
|---|---|---|---|
| 1 | Global setup builds `flora-mint-session` (`--features dev-mint`) | build succeeds | yes |
| 2 | Setup project: apply `dev-seed.sql` + `scripts/dev-smoke-session.sql`, mint Alice/Bob storage states, validate against `GET /api/v1/organizations` | both tokens accepted, ACME org present | yes |
| 3 | `search.e2e.ts` (authenticated search surface) | PASS | yes |
| 4 | `seed-flow.e2e.ts` incl. axe WCAG 2.2 AA (fails on any finding) | PASS with zero axe findings | yes |
| 5 | Teardown: disposable PG container removed, no target DB touched | container absent after run | yes |

Env mirrors CI `e2e-browser` (`FLORA_APP__JWT_SECRET` test value, session TTL 3600,
search/messaging disabled, `E2E_API_ORIGIN`/`E2E_FRONTEND_ORIGIN` local).
`retries: 0, workers: 1` are kept (select-organization rotates the injected jti).
Real load/OOM (spec 210) is NOT covered here: it requires an off-box generator and a
Seed-class host attested by the operator — labeled `[NV]`, never capacity proof.
