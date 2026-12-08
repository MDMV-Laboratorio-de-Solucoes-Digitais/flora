# Release — 181 (documental 0.37.4 -> 0.37.5)

- FR-001..FR-007 (specs/181-channel-file-permissions/spec.md): RBAC
  permission enforcement on channel/message and file mutations; admin
  moderation bypass on message/file delete; seed Member needs no change.
- Contracts: messaging 11->12, files 8->9 (gate total 132->134);
  notifications Member fixture gains `message:write`.
- Rollback: revert the merge commit on dev; no schema migration.
- Version bump/tag remain SWE decisions (manifests stay 0.1.0).
