# Decision — 186 permission-policy single source

Veredito: go

Context: the any-of permission lists now exist in triplicate — module
consts in `channels.rs`, `dms.rs`, `files.rs`, `tasks.rs`, `notes.rs`,
`websocket.rs`, plus a fourth copy of `ALL_PERMISSIONS` in `rbac.rs`,
plus frontend mirrors. Three independent CREATE cycles (181/184/185)
re-verified them identical by hand; the ACRs repeatedly flag the drift
risk (181 L4, 184/185 reviews). A future permission change to one list
silently diverges from the others.

Decision: move every list to one canonical home in `flora-core`
(`models::role::policy`): `Permission::ALL` (full enum set, replacing
rbac's local copy) and the named slices (task/message/channel/file/
note/dm write/edit/delete/assign/attach), with WS and DM write aliases
pointing at the single message-write slice. Route modules import the
constants — zero behavior change: same slices, same order, same guards.
Frontend mirror lists stay as UX copies (the server canonicalizes via
`/roles/me`), but the board's assignee select now hides for users
without `task:assign|admins` (the 183-L2 over-show: backend requires
assign to reassign to others; self-assign stays write-level server-side,
and the select hiding is the conservative UX mirror).

DoD: grep shows exactly one definition per list; full contract sweep
(all 13 modules) green unchanged; rbac /roles/me wildcard still expands
to the identical 27-set (existing contract); clippy/fmt/oracle green.
