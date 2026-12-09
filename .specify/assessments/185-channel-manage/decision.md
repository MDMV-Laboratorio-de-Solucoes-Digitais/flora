# Decision — 185 channel rename/delete with permission enforcement

Veredito: go

Context: `Permission::ChannelDelete` (`channel:delete`) exists in the enum,
seed roles, frontend options, and `ALL_PERMISSIONS`, but **no handler
consults it**: there are no PATCH/DELETE channel routes at all, and the
repository trait's `update`/`delete` are pool-based and unreachable from
HTTP. Channels can be created and messaged but never renamed or removed
through the API — the declared permission is dead. Consumer: workspace
admins/members managing channel lifecycle from the UI.

Decision: implement `PATCH /channels/{id}` (rename; `channel:write` or
admins) and `DELETE /channels/{id}` (hard delete with the existing FK
cascade to messages; `channel:delete` or admins), org-scoped via new
`_in_tx` repository methods inside the tenant transaction (the trait's
pool-based `update`/`delete` stay for compatibility; handlers use the
tx variants, matching create/list). 404 for cross-org/missing (existing
`ChannelNotAccessible`/`ChannelNotFound` semantics preserved: lookup by
id inside the tenant tx, org mismatch handled like list_messages).
Frontend: rename/delete affordances in the channels page gated by the
same lists via PermissionStore (183). Seeded Member keeps rename
(ChannelWrite) but not delete (no ChannelDelete) — documented.

DoD: Member renames (200), Member delete 403 without channel:delete,
admin deletes (204, messages cascade), Viewer 403 on both, cross-org
404/403 consistent with message reads; new contracts prove the matrix;
messaging floor 12->13 (total 138); frontend gates mirror lists.
