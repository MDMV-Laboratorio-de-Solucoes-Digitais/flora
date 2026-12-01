# Release — 141: Gestão de mensagens do próprio autor e autoria escopada à organização

**Data**: 2026-12-01 · **Status**: proposto (tag e bump de manifests ficam com o SWE)

## SemVer

`0.25.1 → 0.25.2` — PATCH documental na linha de releases (manifests permanecem em `0.1.0` até o SWE decidir o bump/tag). Corrige comportamento observável sem alterar o contrato HTTP: autoria de mensagem passa a ser escopada pela organização (nome/avatar `null` para `sender_id` cross-org legado, `sender_id` preservado) e a UI do chat ganha edição/exclusão pelo autor e o selo "editada". Sem migrations e sem dependências novas.

## Changelog

- `T001` (`#492`): `PgUserRepository::find_member_users_in_tx` (JOIN `memberships`); `enrich_messages`/`enrich_single_message` com executor da `TenantTx` + `org_id`, chamados dentro do bloco transacional de `list_messages` (recentes e `?after=`), `post_message`, `edit_message` e `delete_message`; contrato PG18 `db_messages_hide_cross_org_sender_name` e lockstep `messaging 5 -> 6` (`96` total) em `rust.yml`, `check_gate_integrity.py` e `AGENTS.md`.
- `T002` (`#493`): `isEdited` no modelo/mapper; helpers `canManageMessage`/`messageActionEndpoint`; `ChatLayout.svelte` com ações Editar/Excluir apenas para o próprio autor, edição inline (`PATCH`), exclusão com confirmação (`DELETE`), selo `chat.edited`, foco devolvido ao botão/lista, erro `role="alert"`; chaves i18n `chat.*`/`error.*`.
- `T003` (`#494`): Vitest dos helpers, E2E estendido (editar → selo → excluir) com auditoria WCAG 2.2 AA e artefatos R4/R7.

## Evidência de aceite

Ver `.specify/validations/141-chat-ownership/evidence.md` e `validate.md`.

## Rollback

Reverter o merge do PR em `dev` (ou o commit correspondente) e redeployar; sem migrations, sem dados alterados e sem dependências novas.
