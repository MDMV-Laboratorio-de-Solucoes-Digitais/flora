# Release — 216 importação de tarefas em JSON (spec 198)

- Slug: `216-tasks-import`
- SemVer (documental): MINOR — new bulk-create endpoint reusing proven import semantics; no bump in this PR.
- Changelog:
  - `feat(tasks)`: `POST /api/v1/tasks/import/json` creates tasks from a JSON array ({workspace_id, tasks:[{title, description?, status?}]}) with exactly the CSV import's guards (session org, membership, workspace-in-org, TASK_WRITE), per-item validation (shared `validate_import_row`: title ≤255 required, description ≤5000, status via `TaskStatus::from_str` default Todo), skip-and-report summary in the same `TaskImportSummary` shape, and the same 10MiB body cap. JSON titles are not formula-restored (the `'=...` escape is a CSV concern).
  - `test(contract)`: `db_task_import_json_creates_valid_items_and_reports_invalid` (valid items with statuses created, empty-title and bad-status skipped at exact positions, cross-org 422 creating nothing); floor `tasks` 13→14 lockstep (162 total). Closes the import half of the ROADMAP P1 import/export pair (export landed in cycles 190/204).
- Rollback: revert the merge commit (additive route; CSV path behavior-identical).
- Communication: PR body; STATE/PROGRESSO notes.
