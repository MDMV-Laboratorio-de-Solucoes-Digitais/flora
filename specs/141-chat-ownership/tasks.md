# Tasks — 141: Gestão de mensagens do próprio autor e autoria escopada à organização

- [x] **T001** `[141-chat-ownership]` Backend: `find_member_users_in_tx` (JOIN `memberships`), enriquecimento de autor dentro da `TenantTx` nos quatro caminhos (`list`, `list?after`, `post`, `edit`, `delete`), contrato `db_messages_hide_cross_org_sender_name` e lockstep `messaging 5 -> 6` / `96 total`.
  - Aceite: contrato 6/6 com PG18; `sender_name` nulo para autoria cross-org legada com `sender_id` preservado; nome de membro da org resolvido em post/list/catch-up/patch; `check_gate_integrity.py` PASS.
- [x] **T002** `[141-chat-ownership]` Frontend: `isEdited` no modelo/mapper; helpers `chatActions`; ações Editar/Excluir para o próprio autor com edição inline, confirmação de exclusão, selo "editada", foco e regiões vivas; chaves i18n.
  - Aceite: `bun run check` 0/0, `lint` 0, `bun run test:unit -- --run --project server` verde; autores distintos não veem controles.
- [x] **T003** `[141-chat-ownership]` Testes e evidência: Vitest dos helpers, E2E estendido (editar → selo → excluir) com auditoria WCAG 2.2 AA, `test-roadmap.md`, `evidence.md`, `validate.md` e `release.md` (`0.25.1 -> 0.25.2`).
  - Aceite: suíte unit verde, E2E 4+ passed e `0` achados axe; artefatos R4/R7 presentes.
