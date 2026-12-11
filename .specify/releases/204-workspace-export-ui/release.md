# Release — 204 workspace export UI

- Slug: `204-workspace-export-ui`
- SemVer (documental): MINOR (frontend) — new user-facing action on existing endpoint; no bump in this PR.
- Changelog:
  - Tasks page gains an "Exportar workspace" button next to the CSV export: downloads the full workspace JSON (spec 190 endpoint) as `flora-workspace-<id>-export.json`, with pt-BR success/error messages (`tasks.workspaceExported`, `error.exportWorkspace`).
  - New Playwright e2e `workspace-export.e2e.ts`: real download in headless Chromium with JSON assertions (runs in the advisory `e2e-browser` job and locally).
- Rollback: revert the merge commit (frontend-only; backend endpoint unaffected).
- Communication: PR body; STATE/PROGRESSO notes.
