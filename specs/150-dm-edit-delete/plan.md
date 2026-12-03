# Plan - 150: Editar e excluir DMs do próprio autor

## Arquivos

1. `flora-core/src/repositories/dm_repository.rs`
   - adicionar, em `impl PgDmRepository`, métodos inerentes escopados (mesmo padrão dos handlers atuais, que chamam `PgDmRepository::*_in_tx`):
     - `find_message_in_tx(executor, organization_id, conversation_id, message_id) -> Result<Option<DmMessage>>` com `WHERE id = $3 AND conversation_id = $2 AND organization_id = $1`;
     - `update_message_in_tx(executor, organization_id, conversation_id, message_id, content: &str) -> Result<DmMessage>` com `UPDATE dm_messages SET content = $4, updated_at = NOW() WHERE id = $1 AND organization_id = $2 AND conversation_id = $3 RETURNING ...`; `rows_affected == 0`/`fetch_optional` vazio vira `Error::MessageNotFound(message_id)`;
     - `delete_message_in_tx(executor, organization_id, conversation_id, message_id) -> Result<()>` com `DELETE ... WHERE id = $1 AND organization_id = $2 AND conversation_id = $3`; zero linhas vira `Error::MessageNotFound`.
   - não alterar o trait `DmRepository` nem a migration; os novos métodos são usados diretamente pelo handler, como as operações atuais.
   - a atualização não mexe em `dm_conversations.updated_at` (o requisito é `content` + `updated_at` da mensagem); a exclusão é física.

2. `flora-api/src/routes/dms.rs`
   - importar `patch`/`delete` de `axum::routing` e adicionar ao router:
     `.route("/{conversation_id}/messages/{message_id}", patch(edit_message).delete(delete_message))`.
   - adicionar `EditDmMessageRequest { content: String }` (espelha `CreateDmMessageRequest`).
   - `edit_message`: `require_org` → `begin_tenant` → dentro do bloco transacional:
     1. `find_for_participant_in_tx(org, conversation_id, user_id)`; `None` → `Error::Forbidden("Not a conversation participant")` (`403`);
     2. `find_message_in_tx(org, conversation_id, message_id)`; `None` → `Error::MessageNotFound` (`404`);
     3. `message.sender_id != user_id` → `Error::Forbidden("Not the message author")` (`403`);
     4. `content = req.content.trim()`; vazio → `Error::Validation` (`422`); `chars().count() > 10_000` → `Error::Validation` (`422`);
     5. `update_message_in_tx(...)`; enriquecer com `find_member_user`/`DmMessageResponse::with_author` e responder `Json(...)` (`200`).
   - `delete_message`: mesmas checagens 1–3, `delete_message_in_tx`, responder `StatusCode::NO_CONTENT` (`204`).
   - usar `finish_tenant_tx` para commit/rollback; qualquer rejeição faz rollback do que não foi escrito.
   - não emitir evento de realtime nesta fatia.

3. `flora-tests/src/contract/dms.rs`
   - adicionar 5 testes `#[tokio::test] #[ignore = "requires Postgres; ..."]` com prefixo `db_`:
     - `db_dm_edit_message_by_author` — Alice envia, `PATCH` com `"  editada  "` retorna `200`, conteúdo `"editada"`, `updated_at > created_at`, Bob lista o texto novo; sequência de `PATCH` com `""`, `"   "` e `"x".repeat(10_001)` retorna `422` e o conteúdo permanece; exatamente 10_000 caracteres é aceito.
     - `db_dm_delete_message_by_author` — Alice envia, `DELETE` retorna `204`, a listagem fica vazia e a linha some (`COUNT(*) = 0`); repetir o `DELETE` retorna `404`.
     - `db_dm_edit_forbidden_for_non_author` — Bob (participante, não-autor) tenta `PATCH` e `DELETE` na mensagem de Alice; ambos `403`, conteúdo e linha preservados.
     - `db_dm_delete_forbidden_for_non_participant` — Carol (fora da conversa Alice/Bob) tenta `PATCH` e `DELETE`; ambos `403`; a mensagem permanece.
     - `db_dm_edit_delete_reject_message_from_other_conversation` — Alice cria conversas com Bob e Carol; usa o `conversation_id` de Carol com o `message_id` da conversa com Bob; `PATCH` e `DELETE` retornam `404` e a mensagem original permanece.
   - usar os helpers existentes (`seed_org`, `seed_member`, `dms_app`, `authed_json`, `create_dm`, `listed_messages`) e `Uuid::now_v7()` para fixtures isoladas.

4. `.github/workflows/rust.yml`
   - `run_leg dms contract::dms::db_ 6` → `11`.

5. `scripts/ci/check_gate_integrity.py`
   - `FLOORS["dms"]` de `6` para `11`; o total passa a `112` automaticamente (soma dinâmica).
   - lockstep documental: atualizar a linha de pisos em `AGENTS.md` (143/120) de `dms 6`/`107` para `dms 11`/`112`, para a documentação não divergir do oráculo.

6. `apps/frontend/src/lib/api/dms.ts`
   - adicionar `editDmMessage(conversationId, messageId, content): Promise<DmMessage>` com `PATCH` no path `/api/v1/dms/{conv}/messages/{msg}` e `JSON.stringify({ content })`, mapeando via `toDmMessage`;
   - adicionar `deleteDmMessage(conversationId, messageId): Promise<void>` com `DELETE`; `ApiClient.request` já trata `204`;
   - codificar ambos os IDs com `encodeURIComponent`.

7. `apps/frontend/src/routes/(app)/dms/+page.svelte`
   - importar `editDmMessage`/`deleteDmMessage` e `format` de `$lib/i18n`;
   - novo estado: `editingMessageId`, `editDraft`, `confirmingDeleteId`, `isSavingEdit`, `isDeleting`, `messageActionError`, `messageStatus`;
   - `isOwnMessage(message)`: `Boolean(currentUserId()) && message.senderId === currentUserId()`;
   - `isEdited(message)`: `message.updatedAt !== message.createdAt`;
   - `startEditing`/`cancelEditing`/`saveEdit`: editor inline com `textarea` (aria-label `format('chat.editFor', { author })`), Salvar/Cancelar, `trim`, no-op quando vazio/igual, chamada `editDmMessage`, atualização de `messages` pelo id e atualização da prévia da conversa quando a mensagem for a última; erros em `error.editMessage`;
   - `startDelete`/`cancelDelete`/`confirmDelete`: confirmação inline com `chat.deleteConfirm`, chamada `deleteDmMessage`, remoção de `messages`, recálculo da prévia (ou `null` se a conversa ficar vazia) e erros em `error.deleteMessage`;
   - em `setSelectedConversation`, limpar `editingMessageId`, `confirmingDeleteId`, `editDraft` e `messageActionError` (além do `draft` já limpo pelo ciclo 149);
   - renderizar, dentro do `<article>` de cada mensagem (`325-332`):
     - selo `{t['chat.edited']}` quando `isEdited(message)`;
     - para `isOwnMessage(message)`: botões "Editar"/"Excluir" com `aria-label` (`chat.editFor`/`chat.deleteFor`), visíveis no hover/focus-within como no chat;
     - editor inline quando `editingMessageId === message.id` e bloco de confirmação quando `confirmingDeleteId === message.id`;
     - `role="alert"` para `messageActionError` e região `aria-live` para `messageStatus`;
   - não criar chaves i18n: reutilizar `chat.edit`, `chat.delete`, `chat.save`, `chat.cancel`, `chat.deleteConfirm`, `chat.edited`, `chat.editPlaceholder`, `error.editMessage`, `error.deleteMessage`.

8. `apps/frontend/tests/e2e/seed-flow.e2e.ts`
   - após o passo `7b` (com Bob selecionado), adicionar `7c`:
     - preencher o composer com uma mensagem única (`mensagem e2e <suffix>`), enviar e aguardar o `<article>` com o texto;
     - hover no article, clicar em "Editar" (label `chat.editFor` para Alice Admin), preencher o textarea de edição com `mensagem e2e editada <suffix>`, salvar e verificar o texto novo + selo `editada`;
     - clicar em "Excluir", confirmar (`chat.deleteConfirm`) e verificar que o texto sumiu e o estado vazio aparece quando for a única mensagem;
     - manter a auditoria axe de `/dms` após o fluxo;
   - a limpeza inicial de `dm_messages`/`dm_conversations` da org Acme (`65-67`) já garante determinismo entre execuções; não é preciso novo fixture.

## Abordagem das guardas

A ordem participante → mensagem → autor é deliberada. Consultar a mensagem antes da participação permitiria que um não-participante diferenciasse `404` de `403` e inferisse IDs. Depois de confirmar a participação, a busca é limitada por `organization_id` **e** `conversation_id`; uma mensagem de outra conversa do mesmo autor é indistinguível de inexistente (`404`). Só então a comparação de `sender_id` produz `403`, sem alterar nada. A validação de conteúdo fica por último para que usuários sem permissão não recebam pistas de formato.

## Ordem de execução

T001 (repositório) → T002 (rotas/DTO) → T003 (5 contratos + pisos) → T004 (cliente/UI) → T005 (e2e) → T006 (evidência/validate/release) → T007 (ACR).

T004 pode começar em paralelo a T001–T003, mas T005 depende de T004 e da API de T002.

## Comandos

- `cargo fmt --all -- --check`
- `cargo clippy -p flora-core -p flora-api -p flora-tests --all-targets -- -D warnings`
- `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` (11 contratos)
- `python3 scripts/ci/check_gate_integrity.py` (12 legs / 112 contratos)
- `cd apps/frontend && bun run check`
- `bun run lint`
- `bun run test:unit -- --run --project server`
- `bun run build`
- `CI=1 PGPORT=5432 npx playwright test tests/e2e/seed-flow.e2e.ts` (Postgres 18 limpo + API + preview pelo webServer)
- `python3 scripts/ci/check_deploy_workflows.py`

## Riscos

- **Ordem de checagem errada**: mensagem antes de participação vaza existência. Mitigação: participação primeiro e testes de não-participante para `PATCH` e `DELETE`.
- **Confundir não-autor com fora da conversa**: Bob é participante e deve receber `403`; mensagem de outra conversa deve ser `404`. Mitigação: contratos separados e busca escopada por conversa.
- **Exclusão física irreversível**: sem tombstone. Mitigação: confirmação em dois passos na UI, `DELETE` só após confirmação e teste de que a linha some.
- **`updated_at` não avançar**: `UPDATE` deve atribuir `NOW()` explicitamente; o teste compara com `created_at` da inserção.
- **Prévia da conversa obsoleta**: editar/excluir a última mensagem pode deixar o preview antigo na lista. Mitigação: recalcular localmente a partir de `messages` na página.
- **Editor aberto ao trocar de conversa**: `message_id` de outra thread. Mitigação: limpar `editingMessageId`/`confirmingDeleteId` em `setSelectedConversation`.
- **Piso divergente**: o oráculo exige que o número de testes descobertos seja exatamente o piso. Mitigação: adicionar os 5 testes e atualizar `rust.yml` + `FLOORS` no mesmo commit; o total `112` é derivado da soma.
- **E2E residual**: mensagens criadas no passo 7c persistem no Postgres isolado. Mitigação: a limpeza inicial existente já remove `dm_*` da org Acme antes do primeiro `goto('/dms')`.
- **Acessibilidade**: botões só no hover podem sumir do foco. Mitigação: `focus-within:opacity-100`, `aria-label` em cada ação e `aria-live` para status, com axe em `/dms`.

## Fora de escopo

Realtime/WebSocket, não lidos, anexos, DMs em grupo, migration/soft delete/tombstone, histórico de edições, janela de edição, moderação administrativa, exclusão "para mim", denúncia/bloqueio, mudanças de RBAC e redesign da tela.
