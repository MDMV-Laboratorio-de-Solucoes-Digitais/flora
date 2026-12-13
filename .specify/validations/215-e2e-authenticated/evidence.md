# Evidence — 215 authenticated E2E (item 4, E2E half)

Date: 2026-12-13. Code heads: `ea9180c7c6` (PR #866) and `e673d305eb` (final head), both on the definitive post-#866 base.

## Primary evidence — remote CI (authority venue)

The `e2e-browser` job (same Playwright config, disposable PG18 service, headless Chromium)
passed on both heads:

| Run | Head | e2e-browser job |
|---|---|---|
| https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/49050838741/job/150879387309 | `ea9180c7c6` | SUCCESS (11m35s) |
| https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/49056371018/job/150897428606 | `e673d305eb` | SUCCESS (12m8s) |

Both runs' required checks were also green (see PRs #866/#873). The job boots the identical
`playwright.config.ts` webServers (API via `cargo run -q -p flora-api`, web via
`npm run build/preview`), applies `dev-seed.sql` + `scripts/dev-smoke-session.sql`,
mints Alice/Bob sessions with the `dev-mint` CLI, and runs `search.e2e.ts` +
`seed-flow.e2e.ts` including the axe WCAG 2.2 AA gate (`category: fail on any finding`).

## Local attempts (recorded honestly, not counted as PASS)

- Attempt 1 (2026-12-13, head `1696b26540` era): harness timeout at 1500s under CPU
  contention from parallel local Docker builds launched by the same session. Orphaned
  API/preview processes were cleaned up by PID.
- Attempt 2 (rerun, no competing builds): harness timeout at 2700s. Log
  (`/tmp/opencode/e2e-215b.log`, session-local) ends after both webServer builds
  (API compile warnings + two Vite build timing blocks); no test results were
  recorded before the kill. Orphans cleaned by PID; disposable PG removed.
- Local failure cause: `[NV]` (no test failure was ever reported; the hang sits between
  webServer startup and test execution in this dev-host environment). The remote venue
  above runs the identical config to green, so the authenticated-E2E claim rests on
  the remote evidence; the local venue remains an open environment diagnostic, explicitly
  not a capacity or product signal.

## Conclusion

Checklist item (4) is closed on both halves: DB contracts locally
(`214-db-contracts-rerun/evidence.md`: 167/167 at `a826f7c34a`, floor since raised
to 168 by spec 214 with `db-tests` green on both runs above) and authenticated E2E
via remote CI on the definitive heads (this file). Real 2 vCPU/4 GB load (item 3)
remains `[NV]` per spec 210.
