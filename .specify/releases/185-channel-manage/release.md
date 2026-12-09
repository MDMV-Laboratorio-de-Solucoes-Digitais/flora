# Release — 185 (documental 0.37.7 -> 0.37.8)

- FR-001..FR-005 (specs/185-channel-manage/spec.md): PATCH/DELETE
  /channels/{id} with channel:write / channel:delete+admin guards;
  org-scoped _in_tx repo methods; UI rename/delete gated.
- Contracts: messaging 12->13 (gate total 137->138). No migration
  (delete cascades via the existing FK).
- Rollback: revert the merge commit on dev.
- Version bump/tag remain SWE decisions (manifests stay 0.1.0).
