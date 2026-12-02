# Concept - 146: DMs 1:1 por organização

## Schema (migration `20261202000001_dm_conversations.sql`)

- `dm_conversations(id UUID PK, organization_id UUID NOT NULL, user_a_id UUID NOT NULL, user_b_id UUID NOT NULL, created_at, updated_at)` com `CHECK (user_a_id < user_b_id)` para normalizar o par e `UNIQUE (organization_id, user_a_id, user_b_id)` para get-or-create idempotente. FKs para `organizations` e `users`; índices por `(organization_id, user_a_id)` e `(organization_id, user_b_id)`.
- `dm_messages(id UUID PK, conversation_id UUID NOT NULL FK, organization_id UUID NOT NULL, sender_id UUID NOT NULL, content TEXT NOT NULL CHECK (length(content) BETWEEN 1 AND 10000), created_at)` com índice `(conversation_id, created_at, id)` para listagem ascendente paginada.
- RLS por `organization_id` seguindo o padrão das tabelas existentes; sem soft-delete nesta fatia.

## Backend

- **Modelos** (`flora-core/src/models/dm.rs`): `DmConversation`, `DmMessage`, `CreateDmMessageInput` (validação 1..10000) e tipos de projeção da lista (par, preview, horário).
- **Trait** (`flora-core/src/traits/repository.rs`): `DmRepository` com `find_or_create(org, user_a, user_b)`, `list_for_user(org, user_id)`, `find_participant_conversation(org, id, user_id)`, `list_messages(conversation, limit)`, `create_message(...)`; métodos `*_in_tx` para checagem dentro da `TenantTx`.
- **Implementação** (`flora-core/src/repositories/dm_repository.rs`): `PgDmRepository`; `INSERT ... ON CONFLICT (organization_id, user_a_id, user_b_id) DO UPDATE SET updated_at = now() RETURNING *` para idempotência.
- **Rotas** (`flora-api/src/routes/dms.rs`, registradas em `routes/mod.rs`): `GET /api/v1/dms`, `POST /api/v1/dms`, `GET /api/v1/dms/{id}/messages`, `POST /api/v1/dms/{id}/messages`. Org da sessão; `user_id` do par precisa ser membro da org; self e não-membro retornam `422`; acesso de não-participante a mensagens retorna `403`; `limit` default 50, clamp 100; respostas em ordem ascendente.

## Frontend

- `apps/frontend/src/lib/api/dms.ts`: tipos + funções `listDms`, `openDm`, `listDmMessages`, `sendDmMessage` sobre o cliente existente.
- `apps/frontend/src/routes/(app)/dms/+page.svelte`: lista de conversas com nome/avatar/preview/horário, seleção de membro para abrir DM, painel de mensagens e composer; estados de vazio/erro/carregando; acessível (labels, foco, alvos ≥24px).
- `pt-BR.ts`: remover as chaves de indisponibilidade e adicionar `dms.listTitle`, `dms.newConversation`, `dms.empty`, `dms.messagePlaceholder`, `dms.send`, `dms.error*` etc.

## Testes

- `flora-tests/src/contract/dms.rs`, 6 contratos: criação idempotente; escopo de lista por participante; envio + listagem com ordem/limite; self e não-membro 422; não-participante 403; conteúdo >10k rejeitado.
- Piso novo `dms: 6` em `FLOORS` e leg `contract::dms::db_` no workflow; `messaging` permanece 11.
- Sonda de browser com dois usuários (Alice/Bob) cobrindo abrir DM, enviar, listar e axe.
