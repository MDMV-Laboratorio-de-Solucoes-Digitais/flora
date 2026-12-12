# Release — 222 assignee_id no import de tarefas (spec 204)

- Slug: `222-import-assignee`
- SemVer (documental): MINOR — campo opcional novo nos dois formatos de import; no bump in this PR.
- Changelog:
  - `feat(tasks)`: task import (CSV column and JSON field) accepts an optional `assignee_id`. Rows/items are created with that assignee under the same authorization guards as single create (assignee must belong to the session org — 422 otherwise, aborting the import — and `task:assign` permission when assigning to someone else), deduplicated per request, followed by the same best-effort assignment notification as create. Invalid UUIDs in CSV rows skip the row with `invalid assignee_id: …`; JSON keeps whole-request structural rejection. Existing payloads without the field are unchanged.
  - `test(contract)`: both import contracts extended (assignee persisted in both formats, invalid CSV assignee skipped, cross-org assignee aborts creating nothing); `tasks` floor unchanged (14, 162 total).
- Rollback: revert the merge commit (optional-field addition only).
- Communication: PR body; STATE/PROGRESSO notes.
