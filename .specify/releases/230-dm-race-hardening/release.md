# Release — 230 DM race hardening (spec 212)

- Slug: `230-dm-race-hardening`
- SemVer (documental): PATCH — correções de corrida sem mudança de comportamento em fluxo normal; no bump in this PR.
- Changelog:
  - `fix(dms)`: a WS-reconnect catch-up arriving while a load-older prepend is in flight is now deferred (per-conversation flag) and re-fired exactly once by the load-older `finally`, instead of clearing the shared pending buffers and clobbering the list mid-prepend.
  - `fix(dms)`: updates/deletes buffered during the load-older `await tick()` scroll-restore window are drained synchronously right after it (no await between drain and completion, so no interleave window remains), and the conversation-list preview is resynced when a drain applied changes — mirroring the initial-load path.
  - `fix(dms)`: the load-older error banner now compensates scroll by the banner height delta, so reading position does not jump when the error appears.
- Rollback: revert the merge commit (no persisted state; all changes are in-page concurrency guards).
- Communication: PR body (screenshots N/A — normal flow is pixel-identical; the fix targets timing races proven structurally + by the green suite); STATE/PROGRESSO notes.
