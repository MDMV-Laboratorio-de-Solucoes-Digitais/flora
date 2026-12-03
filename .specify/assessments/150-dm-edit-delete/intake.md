# Intake - 150: Editar e excluir DMs do próprio autor

- **Slug**: `150-dm-edit-delete` · **Criado**: 2026-12-03 · **Classificação**: `IMPLEMENTACAO`
- **Origem**: o ciclo 146 entregou DMs 1:1 (listar conversas, abrir, enviar e ler) e declarou edição/exclusão fora de escopo; o ciclo 149 corrigiu o rascunho entre conversas. Hoje uma DM enviada é imutável para sempre.
- **Demanda reformulada**: permitir que o autor de uma mensagem direta edite o conteúdo ou exclua a mensagem, com escopo de autor e de participante, sem migration e sem realtime. A edição atualiza `content` e `updated_at`; a exclusão remove a linha. A UI `/dms` expõe as ações apenas nas mensagens do próprio usuário e mostra o selo "editada".
- **Contrato REST proposto**:
  - `PATCH /api/v1/dms/{conversation_id}/messages/{message_id}` com `{ "content": string }` — `200` com a mensagem atualizada; `403` para não-participante ou não-autor; `404` quando a mensagem não pertence à conversa do path; `422` para conteúdo vazio/só espaços ou acima de 10000 caracteres.
  - `DELETE /api/v1/dms/{conversation_id}/messages/{message_id}` — `204` sem corpo; mesmas guardas de `403`/`404`.
- **Escopo**: métodos de repositório, dois handlers e DTO, 5 contratos DB, piso `dms 6 -> 11` (total `107 -> 112`), cliente/UI de edição e exclusão, selo "editada" e passo e2e de enviar → editar → excluir.
- **Fora de escopo**: realtime/WebSocket, não lidos, anexos, DMs em grupo, migration/tombstone, histórico de edições, janela de edição, moderação administrativa e exclusão "para mim" versus "para todos".
- **Evidência de código**:
  - `flora-api/src/routes/dms.rs:228-235` registra apenas `GET/POST` em `/{conversation_id}/messages`; `post_message` em `387-430` valida e insere.
  - `flora-core/src/repositories/dm_repository.rs:32-207` expõe somente `find_or_create`, `find_for_participant`, `list_for_user`, `list_messages` e `create_message`.
  - `flora-core/src/migrations/sql/20261202000001_dm_conversations.sql:22-31` já tem `content` com `CHECK (char_length BETWEEN 1 AND 10000)` e `updated_at`, então não é necessária migration.
  - `apps/frontend/src/lib/api/dms.ts:96-126` tem apenas `listDms`, `openDm`, `listDmMessages` e `sendDmMessage`; `apps/frontend/src/routes/(app)/dms/+page.svelte:325-332` renderiza cada mensagem como `<article>` imutável.
  - `.github/workflows/rust.yml:113` e `scripts/ci/check_gate_integrity.py:45` fixam o piso `dms` em 6 (107 total).
- **Aberto**: nenhum bloqueio. A decisão de exclusão física é compatível com o schema atual (não há coluna `is_deleted` nem requisito de tombstone); qualquer soft delete exigiria migration e fica fora desta fatia.
