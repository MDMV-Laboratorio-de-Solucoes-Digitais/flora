# Release — 187 (documental 0.37.9 -> 0.37.10)

- FR-001..FR-005 (specs/187-channel-soft-delete/spec.md): channels gain
  is_deleted/deleted_at; DELETE soft-deletes (data preserved); every read
  path filters deleted channels; POST /channels/{id}/restore
  (channel:write|admins) brings a channel back with its messages.
- Contracts: messaging assertions extended inside the existing deletion
  case (floor stays 13; total 138). Additive migration only.
- Rollback: revert the merge commit on dev (columns stay inert).
- Version bump/tag remain SWE decisions (manifests stay 0.1.0).
