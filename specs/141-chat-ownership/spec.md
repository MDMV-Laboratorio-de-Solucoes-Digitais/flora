# Spec — 141: Gestão de mensagens do próprio autor e autoria escopada à organização

## Contexto

O backend já permite ao autor editar e excluir a própria mensagem e o WebSocket já entrega `MessageUpdated`/`MessageDeleted`, mas o chat não expõe nenhum controle e nunca sinaliza mensagem editada. Em paralelo, o enriquecimento de autor resolve `sender_name`/`sender_avatar_url` sem escopo de organização e fora da `TenantTx`, repetindo a classe de vazamento corrigida no ciclo 140 para tarefas.

## Requisitos Funcionais

- **FR-001 (`T001`)**: `GET /api/v1/channels/{id}/messages` (recentes e `?after=`), `POST`, `PATCH` e `DELETE` devem resolver `sender_name`/`sender_avatar_url` apenas para usuários com membership na organização da sessão e dentro da `TenantTx`. Mensagem cujo `sender_id` não tem membership (linha legada) deve devolver `sender_name: null`/`sender_avatar_url: null` mantendo `sender_id`; membros da organização continuam resolvidos.
- **FR-002 (`T001`)**: novo `PgUserRepository::find_member_users_in_tx(conn, organization_id, ids) -> Result<Vec<User>>` com `JOIN memberships`; contrato PG18 `db_messages_hide_cross_org_sender_name` elevando o piso `messaging` `5 -> 6` (`95 -> 96` total) em lockstep (`rust.yml`, `check_gate_integrity.py`, `AGENTS.md`).
- **FR-003 (`T002`)**: `ChatLayout.svelte` deve exibir, apenas nas mensagens do próprio autor (top-level), ações "Editar" e "Excluir"; edição inline com `textarea` + Salvar/Cancelar chamando `PATCH /api/v1/channels/{id}/messages/{msg_id}`; exclusão com confirmação inline chamando `DELETE`; o estado local é atualizado via `messageStore` (upsert/remove).
- **FR-004 (`T002`)**: `toMessage` deve mapear `isEdited` de `is_edited`, e mensagens editadas devem exibir o selo `chat.edited` ao lado do horário.
- **FR-005 (`T002`)**: acessibilidade — controles com rótulos acessíveis, `textarea` rotulado, foco movido para a edição e devolvido ao botão de ação ao salvar/cancelar, confirmação de exclusão acessível, erro em `role="alert"` e sucesso/estado em região viva; `bun run test:e2e` mantém `0` achados WCAG 2.2 AA.
- **FR-006 (`T003`)**: cobertura Vitest `server` dos helpers puros (`canManageMessage`, `messageActionEndpoint`), extensão do E2E (`seed-flow`) para editar → selo "editada" → excluir, e artefatos `test-roadmap.md`/`evidence.md`/`validate.md`/`release.md`.

## Não-objetivos

- Editar/excluir respostas de thread pela UI (o endpoint já aceita; UI fica para o próximo ciclo).
- Moderação por Admin/Owner, histórico de versões, migrations, mudança de contrato HTTP, DMs.
