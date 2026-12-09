# Release — 183 (documental 0.37.5 -> 0.37.6)

- FR-001..FR-005 (specs/183-my-permissions/spec.md): `GET /api/v1/roles/me`
  with canonicalized self permissions (membership-only guard);
  PermissionStore + hasPermission in the frontend; write affordances
  hidden for users lacking the permission (tasks/notes/channels/files).
- Contracts: rbac 6->7 (gate total 135->136). No schema migration.
- Rollback: revert the merge commit on dev.
- Version bump/tag remain SWE decisions (manifests stay 0.1.0).
