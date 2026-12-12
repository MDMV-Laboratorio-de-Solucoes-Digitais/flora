# Release — 224 responsável no import CSV (spec 206)

- Slug: `224-import-csv-assignee`
- SemVer (documental): MINOR — campo opcional novo no import CSV; no bump in this PR.
- Changelog:
  - `feat(tasks)`: CSV import accepts an optional `assignee_id` multipart form field. Rows without a column assignee (column absent or cell empty) are created with the form assignee under the same spec-204 guards (org membership + `task:assign` for someone else, deduplicated, aborting the import on failure) and the same best-effort assignment notification; an explicit cell UUID still wins, and an invalid cell still skips the row. An invalid form UUID is rejected with 422 before anything is created. Requests without the field behave exactly as before.
  - `feat(frontend)`: the tasks page appends `assignee_id` to the CSV upload when the import assignee picker (spec 205) is set — JSON import unchanged.
  - `test`: CSV contract extended in place (form default persisted, invalid form 422; `tasks` floor unchanged at 14/162) and the late import e2e file gains the CSV picker case with DB assertion. Before/after screenshots versioned under `validations/224-import-csv-assignee/captures/`.
- Rollback: revert the merge commit (optional-field addition only).
- Communication: PR body with embedded before/after PNGs (raw URLs); STATE/PROGRESSO notes.
