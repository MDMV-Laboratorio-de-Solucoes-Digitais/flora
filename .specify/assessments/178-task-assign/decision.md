# Decision — 178 task:assign enforcement

Veredito: go

Context: cycle 177 enforced task:write/task:delete on task mutations but
explicitly deferred `task:assign`: the seed Member role lacked it, so
enforcing then would have broken valid Member flows without a role
migration. The declared permission exists (canonical `task:assign`,
legacy `TaskAssign`, in the enum and in `rbac_service` defaults) but no
handler consults it — any writer can assign any task to anyone.

Decision: complete the matrix now that roles can be aligned in the same
change — add `task:assign`/`TaskAssign` to the Member role at both
creation sites (runtime org creation in `org.rs`, `dev-seed.sql` seed)
and enforce it exactly on assignment transitions:

- create with `assignee_id` set and different from the caller;
- update where the effective assignee changes to a different non-null
  user (unassigning to null stays writer-level, self-assignment stays
  writer-level);
- bypass: `workspace:admin` | `org:admin` (consistent with 177).

DoD: writer-without-assign gets 403 creating an assigned task and
reassigning via PATCH, but 201/200 unassigned and on unassign; assigner
and admins succeed; notifications Member fixture gains `task:assign`;
new DB contract proves the matrix; tasks floor 12->13 (total 132).
Server-side only (frontend hiding remains a follow-up needing a
permissions-exposure API).
