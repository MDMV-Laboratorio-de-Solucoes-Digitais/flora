# Flora frontend —Modern Web Guidance (cycle 165)

## Browser target (two levels)

- **Floor — Widely available**: all core flows (auth, org/workspace, channels, DMs, tasks, files, search) must work in browsers where the baseline features are widely available. Declared in `package.json` `browserslist` as `baseline widely available`; Vite/esbuild consume it.
- **Progressive — Baseline 2024**: newer capabilities may be used for enhancements only, guarded by `@supports`, with a usable fallback in the floor tier. No polyfills for legacy browsers (decision: AVOID).
- Manual smoke on Safari/iOS and mainstream webviews is the governance check for the floor tier (CI's Playwright project is Chromium-only — a known coverage limit, not a substitute).

## Package manager by environment

- **CI and local dev**: Bun (`bun install`, `bun run …`) from `bun.lock` — the canonical workflow.
- **Docker image**: `npm ci` from the synchronised `package-lock.json` on `node:22-alpine` with `engine-strict=true`. When dependencies change, both lockfiles must be regenerated from the same `package.json`; do not let them drift.
- `engines.node: >=22.20.0` is the declared floor. Installing skills or running the MWG tooling also needs it.

## Governed skill (pin + telemetry)

- The `modern-web-guidance` skill is vendored **per repository** at `.agents/skills/modern-web-guidance` — all 215 files are git-tracked, and that committed corpus is the actual reproducible pin. `skills-lock.json` records the folder `computedHash` used by `skills update` drift detection; `skills experimental_install` re-fetches from the upstream default HEAD and does **not** verify that hash in CLI 1.7.4, so it is a convenience, not a cryptographic restore. Upstream has no semver/tag/SHA; never use `@latest` forms of `skills`/`modern-web-guidance`.
- The global `~/.agents/skills` copy is an operator fallback, **not** the source of truth for this repo. Never invoke `@latest` forms of `skills`/`modern-web-guidance` in documentation or automation.
- Telemetry is off by default in dev and CI: `DISABLE_TELEMETRY=1` + `DO_NOT_TRACK=1` are set in `.github/workflows/ci.yml` for the frontend job and must be exported locally before any skills/MWG command.

## `legacy-scan`

- Run pinned and periodically (release/quarter), **not** as a CI gate: `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1 npx -y modern-web-guidance@1.0.3 legacy-scan apps/frontend --json`. Triage findings against a rubric; the existing gates (svelte-check, ESLint, axe WCAG 2.2 AA, Vitest, Playwright) remain authoritative.
- Known blind spot: the scanner does not inspect CSS inside Svelte `:global(...)` blocks (upstream issue #3686). Zero findings there does **not** mean no legacy usage — keep the normal gates.
