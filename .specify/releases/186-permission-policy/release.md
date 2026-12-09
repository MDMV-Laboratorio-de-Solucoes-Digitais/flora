# Release — 186 (documental 0.37.8 -> 0.37.9)

- FR-001..FR-005 (specs/186-permission-policy/spec.md): permission policy
  lists centralized in `flora-core` (`Permission::ALL` + `models::role::policy`);
  route modules import them (behavior preserved, proven by the unchanged
  138-contract sweep); board assignee select gated by task:assign.
- No floor change (138 contracts, expectations untouched). No migration.
- Rollback: revert the merge commit on dev.
- Version bump/tag remain SWE decisions (manifests stay 0.1.0).
