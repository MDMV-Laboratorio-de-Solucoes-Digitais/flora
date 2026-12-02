# Plan — 141: Gestão de mensagens do próprio autor e autoria escopada à organização

## Arquitetura da Mudança

1. **Backend (`flora-core`, `flora-api`, `flora-tests`)**:
   - `flora-core/src/repositories/user_repository.rs`: `find_member_users_in_tx` (inherent `impl PgUserRepository`) com `JOIN memberships` filtrado por `organization_id`; ids vazios → `Vec::new()`; colunas idênticas a `find_by_ids_in_tx` (inclui `avatar_url`).
   - `flora-api/src/routes/channels.rs`: `enrich_messages(state, executor, org_id, msgs)` e `enrich_single_message(state, executor, org_id, msg)` usando o novo método; chamadas movidas para dentro dos blocos transacionais de `list_messages` (recentes e catch-up), `post_message`, `edit_message` e `delete_message`, devolvendo a resposta já enriquecida para uso pós-commit (notificação/emit).
   - `flora-tests/src/contract/messaging.rs`: `db_messages_hide_cross_org_sender_name` cria a linha legada via `PgMessageRepository::create_in_tx` em transação crua do pool (bypass da API) com `sender_id` de outra organização.
   - Lockstep: `run_leg messaging ... 6`, `FLOORS["messaging"] = 6`, `AGENTS.md` (`messaging 6`, `96` total).
2. **Frontend (`apps/frontend`)**:
   - `types/models.ts` + `api/mappers.ts`: campo `isEdited` mapeado de `is_edited`.
   - `lib/utils/chatActions.ts` (novo): `canManageMessage(message, currentUserId)` e `messageActionEndpoint(channelId, messageId)` (encode).
   - `components/chat/ChatLayout.svelte`: ações por mensagem do autor (hover + `focus-within`), edição inline (`textarea`, Salvar/Cancelar, `PATCH`), exclusão com confirmação inline (`DELETE`), selo `chat.edited`, foco devolvido (`#message-edit-<id>`, `#message-action-<id>`), erro `role="alert"`, `aria-live`.
   - `i18n/pt-BR.ts`: chaves `chat.edit`, `chat.delete`, `chat.save`, `chat.cancel`, `chat.deleteConfirm`, `chat.edited`, `chat.editPlaceholder`, `error.editMessage`, `error.deleteMessage`.
   - `tests/unit/chat-message-actions.test.ts` (novo) e `tests/e2e/seed-flow.e2e.ts` (editar → selo → excluir).
3. **Evidência**: `test-roadmap.md`, `evidence.md`, `validate.md`, `release.md` (`0.25.1 -> 0.25.2`, PATCH documental).

## Ordem

`T001` (backend + contrato + lockstep) e `T002` (frontend) são disjuntos e podem rodar em paralelo após o scaffold SDD; `T003` (testes/evidência) fecha depois dos dois.

- **Correção - 2026-12-02**: os seletores reais são `#message-edit-btn-<id>` e `#message-delete-btn-<id>`; os botões agrupados em `#message-orphan-actions-<id>` existem para múltiplas mensagens órfãs do mesmo autor.
