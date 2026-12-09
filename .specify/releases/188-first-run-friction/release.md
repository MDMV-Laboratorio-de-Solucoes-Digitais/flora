# Release — 188 (documental 0.37.10 -> 0.37.11)

- FR-001..FR-006 (specs/188-first-run-friction/spec.md): first visit follows the OS theme (`system` setting, explicit Claro/Escuro still win, live OS changes tracked); exactly-one-organization users land on /tasks without a click via the existing select-organization endpoint (0 or ≥2 organizations unchanged); member-add submit errors render inside the form with focus/describedby and an in-place "Adicionar conta existente" reuse action (existing credential untouched).
- No backend, migration, endpoint, or DB floor changes (138 intact). The 409 anti-takeover contract (135) is preserved; password reset by org admin remains deferred by the assessment (item 4).
- Rollback: revert the merge commit on dev (a stored `system` value is ignored by older builds and falls back to their previous light default; no data migration involved).
- Version bump/tag remain SWE decisions (manifests stay 0.1.0).
