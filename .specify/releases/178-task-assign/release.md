# Release — 178 (documental 0.37.3 -> 0.37.4)

- FR-001..FR-003 (specs/178-task-assign/spec.md): `task:assign`
  enforcement on assignment transitions; Member role gains the permission
  at both creation sites (runtime org creation + dev seed).
- Contracts: tasks 12->13 (gate total 131->132); notifications Member
  fixture gains `task:assign`.
- Migration `20261208000001_member_task_assign.sql` backfills `task:assign`/`TaskAssign` on pre-existing builtin Member roles (data-only; appends to the JSONB permission list).
- Rollback: revert the merge commit on dev (the backfilled permission string becomes inert; no schema change to undo).
- Version bump/tag remain SWE decisions (manifests stay 0.1.0).
