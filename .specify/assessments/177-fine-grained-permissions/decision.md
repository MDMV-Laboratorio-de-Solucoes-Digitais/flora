# Decision — 177 fine-grained permissions enforcement

Veredito: go

Context: roles declare granular permissions (`task:write`, `task:delete`,
`workspace:write`, `workspace:admin`, ...; canonical + legacy names via
`Role::has_permission`), and some route families enforce them
(`workspace.rs` create/update, `rbac.rs`, `hitl.rs`). Task and note
mutations check only membership: a read-only Viewer can create/edit tasks
and notes and anyone member can delete them. That is the named P1 gap
"permissões finas/compartilhamento" in OBJETIVO/ROADMAP.

Decision: enforce on mutations only, mirroring the `workspace.rs` pattern
(membership role resolved inside the tenant tx, fail closed with
`Error::Forbidden`):

- tasks create/update/CSV-import: `task:write` | `workspace:admin` | `org:admin`
- tasks delete: `task:delete` | `workspace:admin` | `org:admin`
- notes create/update: `workspace:write` | `workspace:admin` | `org:admin`
- notes delete: `workspace:admin` | `org:admin`

Reads stay membership-gated this cycle (custom roles without read
permissions must not lose list/search flows); CSV export is read-like.
Member seed role (TaskWrite/WorkspaceWrite) keeps write flows; Member
loses deletes (no admin) — intended. Admin/Owner pass via admin perms.

DoD: Viewer-role user gets 403 on POST/PATCH/DELETE tasks+notes and CSV
import; Member/Admin flows unchanged; new DB contracts prove both sides;
existing tasks/notes contracts and gate floors stay green (floors rise by
the new contracts).
