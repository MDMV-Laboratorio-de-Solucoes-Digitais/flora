# Release — 203 workspace export (spec 190)

- Slug: `203-workspace-export`
- SemVer (documental): MINOR — new API surface (workspace JSON export); no version bump in this PR (tags remain SWE actions).
- Changelog:
  - `GET /api/v1/workspaces/{workspace_id}/export` (new): membership-gated JSON export of one workspace — metadata, members, tasks, notes, channels with messages, and file metadata — in a single tenant transaction, deterministically ordered, with attachment filename. File bytes and DMs excluded by design (documented).
  - `test(contract)`: two new DB contracts in the `workspace` leg (full-content member export; non-member 403 / cross-org 422); floor `workspace` 3→5 lockstep (159 total).
- Rollback: revert the merge commit (additive endpoint; no migration).
- Communication: PR body; STATE/PROGRESSO notes.
