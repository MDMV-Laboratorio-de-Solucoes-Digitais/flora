# Research - 150: Editar e excluir DMs do próprio autor

- **Slug**: `150-dm-edit-delete` · **Criado**: 2026-12-03
- **Pesquisa externa**: não necessária. Os métodos HTTP `PATCH`/`DELETE`, o roteamento Axum e o padrão de edição já usado em mensagens de canal são suficientes; não há biblioteca, serviço ou decisão externa nova.

## Evidência local

### Backend

- **Rotas atuais**: `flora-api/src/routes/dms.rs:228-235` cria o router aninhado em `/api/v1/dms` (`flora-api/src/routes/mod.rs:44`) e registra somente `GET`/`POST` em `/{conversation_id}/messages`. Não existe path com `{message_id}`.
- **Envio e validação**: `post_message` (`dms.rs:387-430`) exige participação via `find_for_participant_in_tx` (`403`), valida `content.trim()` não vazio e até 10000 caracteres (`422`), cria a mensagem e enriquece o autor com `find_member_user`.
- **Resposta de mensagem**: `DmMessageResponse` (`dms.rs:94-134`) expõe `id`, `conversation_id`, `sender_id`, `sender_name`, `sender_avatar_url`, `content`, `created_at` e `updated_at`; `with_author` reidrata o nome/avatar. Não há campo `is_edited`.
- **Repositório**: `dm_repository.rs:32-207` só tem leitura/criação. `create_message_in_tx` (`173-207`) insere e atualiza `dm_conversations.updated_at`; não há update/delete de mensagem.
- **Schema**: `dm_messages` já tem `content`, `created_at` e `updated_at`, com `CHECK (char_length(content) BETWEEN 1 AND 10000)` (`20261202000001_dm_conversations.sql:22-31`). `dm_messages` tem RLS e FK para `dm_conversations`; não há coluna `is_deleted`.
- **Trait**: `DmRepository` (`flora-core/src/traits/repository.rs:251-282`) reflete apenas as operações atuais. Os handlers de DM chamam métodos inerentes de `PgDmRepository` (não o trait), então os novos métodos podem seguir o mesmo padrão sem alterar o trait.
- **Erros**: `Error::Forbidden` mapeia para `403`; `Error::MessageNotFound` para `404`; `Error::Validation` para `422` (`flora-core/src/error.rs:291-315`). `finish_tenant_tx` (`dms.rs:210-226`) preserva o erro e faz rollback.
- **Padrão análogo**: mensagens de canal já têm `PATCH`/`DELETE` em `flora-api/src/routes/channels.rs:575-674`, com `403` para não-autor, `404` para mensagem fora do canal e `204` no delete. O DM pode repetir a ordem de checagem, mas com exclusão física.

### Frontend

- **Cliente**: `apps/frontend/src/lib/api/dms.ts:96-126` só expõe listar/abrir/enviar. `ApiClient.request` já trata `204` como corpo vazio (`client.ts:127-130`).
- **Página**: `dms/+page.svelte:22-34` mantém `messages`, `selectedConversationId` e o usuário atual via `authState.user.id` (`currentUserId`, linhas 40-43). As mensagens são renderizadas em `325-332` com autor, horário e conteúdo, sem ações.
- **Envio**: `sendMessage` (`158-190`) anexa a mensagem local e limpa o rascunho só no sucesso.
- **Padrão de edição existente**: `ChatLayout.svelte` implementa edição inline, confirmação de exclusão, selo `chat.edited` e foco/aria-live (`linhas 130-225` e `305-380`). As chaves `chat.edit`, `chat.delete`, `chat.save`, `chat.cancel`, `chat.deleteConfirm`, `chat.edited`, `chat.editPlaceholder`, `error.editMessage` e `error.deleteMessage` já existem em `pt-BR.ts:159-165` e `383-385`; nenhuma chave nova é necessária.
- **E2E**: `seed-flow.e2e.ts:65-67` limpa `dm_messages`/`dm_conversations` da org Acme no início; `7b` (`455-483`) já abre Bob/Carol e exercita rascunho. O seed tem Alice Admin como autora, Bob Builder e Carol Viewer na mesma org.
- **Gate**: `rust.yml:113` roda `run_leg dms contract::dms::db_ 6`; `check_gate_integrity.py:42-55` tem `FLOORS["dms"] = 6`. O oráculo descobre os testes ignorados via `cargo test --list` e exige correspondência exata entre filtro e piso (`check_gate_integrity.py:125-173`).

## Alternativas

1. **Edição/exclusão in-place com `PATCH`/`DELETE` e guarda de autor (escolhida)** — reusa o schema e os padrões de tenancy/erro; exclusão física é compatível com a ausência de tombstone. Menor superfície e sem migration.
2. **Soft delete com `is_deleted`/tombstone** — exigiria migration, mudanças em todas as leituras e decisões de retenção; o DoD pede que a mensagem seja removida, não preservada como lápide.
3. **Janela de edição (ex.: 15 minutos)** — adiciona política, relógio e testes de borda sem requisito de produto; fica para uma fatia futura se houver demanda.
4. **Ocultar apenas no cliente** — não remove a mensagem para o par e não tem autoridade; rejeitada.

## Riscos técnicos

- **Vazamento por ordem de checagem**: verificar a mensagem antes da participação revelaria a existência de IDs. A ordem deve ser participante da conversa (`403`) → mensagem no escopo da conversa/org (`404`) → autor (`403`).
- **`403` versus `404`**: uma mensagem de outra conversa do mesmo autor deve ser `404` porque o path não a contém; um não-participante deve receber `403` sem aprender se a mensagem existe.
- **`updated_at` igual**: usar `updated_at = NOW()` no `UPDATE`; se o teste comparar com o `created_at` da inserção, requisições separadas garantem avanço.
- **Exclusão física**: é irreversível; a UI deve confirmar antes de chamar `DELETE`, e o e2e deve cobrir o fluxo de confirmação.
- **Preview da conversa**: editar/excluir a última mensagem pode deixar `last_message_preview` velho na lista; a página deve recalcular localmente quando a mensagem afetada for a última.
- **Estado de edição ao trocar de conversa**: um editor aberto para a conversa A não pode continuar ativo em B; o reset de conversa deve limpar `editingMessageId`/`confirmingDeleteId`.
- **Gate dinâmico**: os 5 novos testes ignorados precisam existir com prefixo `db_` e os dois arquivos de piso (`rust.yml` e `FLOORS`) devem mudar juntos para `11`/`112`.
- **E2E residual**: as mensagens criadas no passo novo persistem no Postgres isolado até a próxima execução; a limpeza inicial já cobre `dm_*`, então o passo 7 continua determinístico.
