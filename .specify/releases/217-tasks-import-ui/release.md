# Release — 217 UI de importação de tarefas em JSON (spec 199)

- Slug: `217-tasks-import-ui`
- SemVer (documental): MINOR — frontend consome a capacidade entregue pela spec 198; no bump in this PR.
- Changelog:
  - `feat(frontend)`: the tasks page gains an "Importar JSON" button next to the existing CSV import — same permission/workspace gating and shared busy state, hidden file input accepting `.json`, client-side parse (bare array or `{tasks:[...]}` envelope, invalid files rejected locally in pt-BR before any network call), submission to `POST /api/v1/tasks/import/json`, and the same summary/error reporting (imported/skipped counts + first per-item errors) followed by a board reload.
  - `test(e2e)`: new `import-tasks-json.e2e.ts` performs a real partial import (one valid item created on the board, one empty-title item reported at position 2) against the minted seed world.
- Rollback: revert the merge commit (frontend-only, additive).
- Communication: PR body; STATE/PROGRESSO notes.
