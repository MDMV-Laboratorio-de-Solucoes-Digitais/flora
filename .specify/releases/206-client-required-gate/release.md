# Release — 206 promote client suite to required gate

- Slug: `206-client-required-gate`
- SemVer (documental): PATCH — CI gate strengthening only; no product change, no bump.
- Changelog:
  - `frontend-build` (required) now installs Chromium (`bunx playwright install --with-deps chromium`, same pattern as the `e2e-browser` job) and runs the Vitest `client` project (headless Chromium) after the `server` project. No check name, job id, protection or proof-step semantics change; gate-proof remains the last step.
  - Rationale: the client suite rotted unseen (9 red tests found in cycle 205) precisely because no required gate executed it; this closes that false-green surface.
- Rollback: revert the merge commit (removes the two steps; advisory status quo ante).
- Communication: PR body; STATE/PROGRESSO notes.
