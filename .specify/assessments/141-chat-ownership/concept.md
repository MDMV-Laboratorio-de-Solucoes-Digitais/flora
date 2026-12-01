# Concept — 141: Gestão de mensagens do próprio autor e autoria escopada à organização

## Opção escolhida (correção de leitura + UI sobre API existente)

- **Backend (`T001`)**:
  - `flora-core/src/repositories/user_repository.rs`: novo `find_member_users_in_tx(conn, organization_id, ids) -> Result<Vec<User>>` (JOIN `memberships`, escopo por organização) para preservar `display_name` **e** `avatar_url`.
  - `flora-api/src/routes/channels.rs`: `enrich_messages`/`enrich_single_message` recebem o executor da `TenantTx` e `org_id`, e são chamados **dentro** do bloco transacional de `list_messages` (recentes e catch-up), `post_message`, `edit_message` e `delete_message`; a resposta é usada após o commit para notificação/emit. `sender_name` fica `null` para `sender_id` sem membership na organização, mantendo `sender_id`.
  - Contrato PG18 `db_messages_hide_cross_org_sender_name` (`messaging 5 -> 6`; total `95 -> 96`) em lockstep (`rust.yml`, `check_gate_integrity.py`, `AGENTS.md`).
- **Frontend (`T002`)**:
  - `mappers.ts`/`models.ts`: `isEdited` mapeado de `is_edited`.
  - `status`/helpers puros: `canManageMessage(message, userId)` e `messageActionEndpoint(channelId, messageId)` em `$lib/utils/chatActions.ts`, cobertos por Vitest `server`.
  - `ChatLayout.svelte`: para mensagens do próprio autor, ações "Editar"/"Excluir" (visíveis em hover e `focus-within`); edição inline com `textarea` + Salvar/Cancelar e `PATCH`; exclusão com confirmação inline e `DELETE`; selo "editada" quando `isEdited`; foco devolvido ao botão de ação; erro em `role="alert"`; demais autores não veem controles.
  - `pt-BR.ts`: `chat.edit`, `chat.delete`, `chat.save`, `chat.cancel`, `chat.deleteConfirm`, `chat.edited`, `chat.editPlaceholder`, `error.editMessage`, `error.deleteMessage`.
- **Testes (`T003`)**: Vitest dos helpers, extensão do E2E (`seed-flow`) para editar → selo → excluir, auditoria WCAG 2.2 AA, evidência e capturas.
