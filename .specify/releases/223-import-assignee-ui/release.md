# Release — 223 responsável no import pela UI (spec 205)

- Slug: `223-import-assignee-ui`
- SemVer (documental): MINOR — seletor novo na página de tarefas; no bump in this PR.
- Changelog:
  - `feat(frontend)`: tasks page gains an optional "Responsável no import" picker (reusing the member options already loaded for the assignee filter). On JSON import, the selected assignee is injected only into items that do not declare `assignee_id` (explicit values, including `null`, are preserved verbatim); with no selection the payload goes exactly as before. CSV file import is unchanged (the file column remains the source). No backend change — spec 204 guards remain authoritative.
  - `test(frontend)`: unit coverage for the pure injection helper (server project, 4 cases) and the `workspace-import-json` e2e gains the picker case (assigns the smoke user, `null` preserved, asserted in the DB). Before/after screenshots versioned under `validations/223-import-assignee-ui/captures/`.
- Rollback: revert the merge commit (additive picker + client-side injection only).
- Communication: PR body with embedded before/after PNGs (raw URLs); STATE/PROGRESSO notes.
