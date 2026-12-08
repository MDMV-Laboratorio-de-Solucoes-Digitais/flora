# Decision — 181 channel/file permission enforcement

Veredito: go

Context: cycles 177/178 enforced declared RBAC permissions on task and
note mutations. Channel/message and file mutations still check only
membership (plus authorship/ownership where applicable): a read-only
Viewer can create channels, post/edit/delete own messages and upload
files. The seed Member role already holds ChannelWrite/MessageWrite/
FileWrite, so enforcing now breaks no seed flow — unlike 177, no role
migration is needed. This closes the named follow-up "enforcement em
channels/files/messages".

Decision (mirroring 177 policies; authorship rules unchanged and kept):

- create channel: `channel:write|workspace:admin|org:admin`
- post message: `message:write|channel:write|workspace:admin|org:admin`
- edit own message: `message:edit|message:write|workspace:admin|org:admin`
  (author check first, unchanged)
- delete message: `message:delete|workspace:admin|org:admin` — authors
  need this list to delete their own; any holder of the list (incl.
  admins) moderates others' messages; authorship check/message kept
  for non-holders
- upload file (multipart + metadata): `file:write|workspace:admin|org:admin`
- delete file: `file:delete|workspace:admin|org:admin`; owner-without-
  delete may still delete own file (author/owner path preserved);
  admins may delete others' files (new bypass, owner rule relaxed for admins)

Reads stay membership-gated, per the 177 decision. The WebSocket post path gets the same message-write guard (ACR r1 M1 residual closed in-scope: real socket contract with an already-locked tokio-tungstenite dev-dependency).

DoD: Viewer-role actor gets 403 on channel create, message post/edit/
delete and file upload; Member flows unchanged; admin deletes another
user's message/file where policy allows; new contracts prove message
and file matrices; messaging floor 11->12, files floor 8->9 (total
132->134). WebSocket message path is out of scope this cycle (named
follow-up: the WS handler posts messages without the HTTP guard).
