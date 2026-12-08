# Release — 177 (documental 0.37.2 -> 0.37.3)

- FR-001..FR-005 (specs/177-fine-grained-permissions/spec.md): RBAC
  permission enforcement on task/note mutations via shared tenant helper.
- Contracts: tasks 11->12, notes 2->3 (gate total 129->131).
- Rollback: revert the merge commit on dev; no schema migration involved.
- Version bump/tag remain SWE decisions (manifests stay 0.1.0).
