# Evidence — 188 first-run friction

Executed 2026-12-09 in worktree `.specify/queue/worktrees/188-first-run-friction`
(feature/188-first-run-friction) against disposable PostgreSQL 18 container
`flora188-pg` (port 15432, db `flora`; dropped after the cycle) and headless
Chromium (Playwright, Desktop Chrome 1280x720, `colorScheme: dark` for the
paired captures). Local venue note: the machine-wide cargo wrapper
(`~/.local/bin/cargo`, flock-serialized) deadlocks Playwright's webServer
against its global-setup mint build, so E2E/gates here ran with the real
rustup cargo first in PATH — same compiler/toolchain, no gate semantics
changed; CI is unaffected `[NV]` until observed on the PR head.

| Step | Command / action | Observed | PASS/FAIL | Capture |
|---|---|---|---|---|
| 1 frontend static | `bun run check`; `bun run lint`; `bun run build`; Vitest `--project server` | svelte-check 0 errors/0 warnings; prettier+eslint clean; build ok; 31 files / 152 tests passed | PASS | terminal |
| 2 Rust gates | `cargo fmt --check`; clippy `-D warnings`; `cargo deny check bans licenses sources`; `cargo build/test --workspace`; oracle + deploy-workflow guards | fmt/deny/clippy/build/test exit 0 (138 DB contracts ignored as designed); oracle PASS (13 legs, 138 floors unchanged); deploy workflows PASS + self-test PASS | PASS | terminal |
| 3 E2E | `bun run test:e2e` (setup + search + seed-flow, E2E_SCREENSHOT_DIR=/tmp/e2e188-shots) | 4 passed (6.3m): flow incl. 188 step 10b — recreate Carol with local-account creation 409, `#member-submit-error` visible+focused, describedby wired, reuse action 201; axe WCAG 2.2 AA assertions inside seed-flow passed | PASS | /tmp/e2e188-shots/*.png (session-local) |
| 4 theme pair | headless script vs baseline `2b5eb8d85` build (4173) and new head (4173), `colorScheme: dark`, no stored theme, `/settings` | before: `rootDark=false`, buttons [Claro, Escuro]; after: `rootDark=true`, stored=null, buttons [Claro, Escuro, Sistema] (Sistema pressed, "Seguindo o sistema: tema escuro.") | PASS | sha256 antes-tema 0c042a70…, depois-tema 814c6b50… |
| 5 member-error pair | same script: revoke Carol 204, recreate with creation checked+password, submit | before: 409, `SUBMIT_ERROR_IN_FORM false`, reuse button absent (manual uncheck→201); after: 409, error inside form + focused, `Adicionar conta existente` → 201 | PASS | sha256 antes-membro 524a35dc…, depois-membro bbb72821… |
| 6 single-org pair | same script from `/select-org` | before: `MANUAL_SELECT_NEEDED` (click Acme → /tasks); after: `AUTO_SELECTED true` (POST select-organization 200 → /tasks, subsequent APIs all 200) | PASS | script stdout + DB session rotation rows |
| 7 remote | required checks on PR head + independent ACR | recorded on the PR | see PR | GitHub URL in STATE.md |

Capture integrity (files kept in session `/tmp/cap188/` during review; binary
attach via `gh gist create` refused — "binary file not supported" — so the PR
attachment mechanism stays `[NV]`):
antes-tema.png `0c042a70565acfe6ec477d85f3e84cf9cc2251b95408618b94c5fecccc0c36b4`;
depois-tema.png `814c6b50e07828cffe0cc5d25977333cc9ae529b7400f7e0c5fcd6c818a16551`;
antes-membro-erro.png `524a35dc2ed261f4d2d6841518a39ee0cfa598513d2a5d5c05ce8b872a029d71`;
depois-membro-erro.png `bbb728219f7a8adc2b21e88eb0fe678018a48a852096a5ebc396acfd6d81c22a`.

E2E fixture notes (proven during execution, fixed in the test): Alice and Bob
each have exactly ONE organization in dev-seed.sql (the old "seed has more
than one organization" comment was stale); the search test file, running
first, now consumes the shared minted jti via auto-select rotation, so
seed-flow re-applies `scripts/dev-smoke-session.sql` (upsert reactivates the
fixed-jti session) before its first navigation. One intermediate E2E failure
was local rate-limit 429 from the long-lived manual API (fresh restart →
green); not a product defect.

## ACR round 1 → fix

Round 1 verdict INCORRECT (C0). High: the media subscription only started
after visiting `/settings` (sole `syncFromEnvironment` caller), so OS theme
changes did not live-update other pages — fixed by syncing at the root layout
mount; pinned by a new seed-flow step (Sistema setting + emulated OS flip
live-updates `/tasks` without revisiting the selector). Mediums fixed:
`applyThemeSetting('system')` now falls back media → root `.dark` → light
(unit-pinned); `app.html` reads the saved choice and the OS preference in
independent try blocks so a throwing `matchMedia` cannot discard a saved
`dark`; E2E gained pins for auto-select-failure-stays-manual (mocked 503)
and the multi-org manual branch (second org created via API, manual click,
SQL cleanup), placed before the existing rate-limit drain wait so the first
minute stays within the limiter (two intermediate 429s and one 420s test
timeout during development motivated the placement and the harness timeouts:
test 420s→600s, global 600s→900s; CI job budget is 30 min). Lows fixed:
reuse offer now requires HTTP 409 exactly; reuse guards before clearing
typed input; explicit `mediaQuery: null` honored; axe audit added with the
focused `#member-submit-error` region visible. Re-verified locally on the
fix head: check 0/0, lint clean, focused unit 20/20, E2E 4/4 (6.6m).
Remote CI on the previous head was all-green incl. advisory e2e-browser
(10m31s); round-2 ACR + fresh required checks on the fix head close the triad.
