# Decision — 184 DM permission enforcement

Veredito: go

Context: cycles 177/178/181 enforced declared RBAC permissions on
task/note/channel/message/file mutations; 182 closed the WS channel post
path; 183 exposed the caller's permissions and hid write affordances on
tasks/notes/channels/files. Direct messages are the last mutation surface
still checking only participation + authorship: a read-only Viewer who is
a conversation participant can post, edit, delete own DMs and attach
files. The seed Member already holds MessageWrite/FileWrite, so enforcing
the 181 lists on DMs breaks no seed flow (Member loses own-DM delete,
exactly as in channels — no `message:delete` in the seed Member role).

Decision: mirror the cycle-181 channel policies on DM mutations:

- post message: `message:write|channel:write|workspace:admin|org:admin`
  (after participant + content validation, before insert)
- edit message: authorship first (unchanged), then
  `message:edit|message:write|workspace:admin|org:admin`
- delete message: authorship first (unchanged), then
  `message:delete|workspace:admin|org:admin` — author must hold the list;
  peer (non-author) still gets the authorship 403 (no moderation bypass
  in DMs: both participants are peers, unlike public channels)
- upload attachment: `file:write|workspace:admin|org:admin` after
  authorship, before any bytes are staged

Reads (list/messages/presence/unread/download) and mark_read stay
participant-gated. Frontend: gate composer, attach, edit/delete actions
with the same lists via PermissionStore (183). The E2E seeded actors are
unaffected (Alice=Admin bypass; Bob=Member holds MessageWrite, which is
in both the post and edit lists).

DoD: Viewer participant gets 403 on DM post/edit/delete/attach while
reads still work; Member flows unchanged except own-delete (403 without
message:delete, mirroring channels); new DB contract proves the matrix;
dms floor 23->24 (total 137); frontend gates mirror the lists; required
checks green.
