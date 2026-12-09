# Decision — 183 my-permissions endpoint + UI gating

Veredito: go

Context: cycles 177/178/181 enforced declared RBAC permissions server-side
on task/note/channel/message/file mutations, and 182 closed the WS path.
The frontend still shows every write affordance to every member: nothing
exposes the caller's own role/permissions (AuthState.user is opaque;
RoleStore loads all roles for admin screens, gated by org:read). A Viewer
clicks Create and gets a 403 toast. This is the named follow-up
"UI permission-aware".

Decision: add `GET /api/v1/roles/me` returning the caller's role
(id/name) plus permissions canonicalized through the `Permission` enum
(wildcard `*` expands to the full canonical set; legacy PascalCase seed
names map to canonical; unknown strings are dropped fail-closed).
Authorization is membership-only (any member may read their OWN role) —
deliberately NOT `require_org_reader_in_tx`, which demands
org:read|org:admin and would 403 a Viewer who most needs the answer.
Frontend: `PermissionStore` + `hasPermission()` helper mirroring backend
semantics (`*` and canonical names; legacy aliases tolerated), loaded
with the session and cleared on org switch/logout. Hide (do not disable)
the highest-value write affordances: task create/edit/delete + CSV
import/upload, note create/edit/delete, channel create + message
composer, file upload. Server enforcement stays authoritative; UX only.

DoD: Viewer session sees no write affordances and cannot reach the
mutation calls from the UI; Member/Admin see them as today; new DB
contract proves /roles/me (canonicalization, wildcards, legacy,
cross-org isolation, 403 non-member); rbac floor 6->7 (total 136);
frontend unit tests for hasPermission; required frontend checks green.
