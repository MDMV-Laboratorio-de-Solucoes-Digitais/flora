# Research - 151: Contagem de não lidos em DMs

- **Slug**: `151-dm-unread` · **Criado**: 2026-12-03
- **Pesquisa externa**: não necessária. `COUNT(*)` por conversa, `TIMESTAMPTZ`, `clock_timestamp()` e subconsulta correlacionada são recursos do PostgreSQL já usados no repositório; não há biblioteca, serviço ou decisão externa nova.

## Evidência local

### Schema e migrações

- **Tabela atual**: `flora-core/src/migrations/sql/20261202000001_dm_conversations.sql:5-19` cria `dm_conversations` com `id`, `organization_id`, `participant_a`, `participant_b`, `created_at`, `updated_at`, `CHECK (participant_a < participant_b)` e `UNIQUE (organization_id, participant_a, participant_b)`. Não há coluna de leitura.
- **Mensagens**: o mesmo arquivo, linhas `31-42`, cria `dm_messages` com `conversation_id`, `organization_id`, `sender_id`, `content`, `created_at` e `updated_at`, além do índice `idx_dm_messages_conversation_created (conversation_id, created_at)`. A contagem de não lidas usa esse índice e não exige índice novo.
- **Ordem**: a migration mais recente é `20261202000001`; `sqlx::migrate!("./src/migrations/sql")` (`flora-core/src/migrations/mod.rs:19-23`) descobre arquivos por nome. `20261204000001_dm_read_state.sql` é a próxima e não precisa de registro manual no `mod.rs`.
- **RLS**: `dm_conversations`/`dm_messages` têm `ENABLE ROW LEVEL SECURITY` nas linhas `44-45` do mesmo arquivo; os handlers já operam dentro de `begin_tenant`, então a migration não mexe em políticas.

### Repositório

- **Listagem**: `flora-core/src/repositories/dm_repository.rs:96-136` (`list_for_user_in_tx`) seleciona `c.id`, o `peer_id` derivado, nome/avatar do par via `JOIN users`, a última mensagem via `LEFT JOIN LATERAL` e `c.updated_at`. Basta acrescentar uma subconsulta correlacionada `unread_count`; não há `GROUP BY`, então a subconsulta por linha é a menor mudança.
- **Get-or-create**: `:32-64` usa `RETURNING` com lista explícita de colunas (`id, organization_id, participant_a, participant_b, created_at, updated_at`). Ao adicionar campos ao modelo `DmConversation`, o `RETURNING` precisa listar as duas colunas novas, senão `from_row` falha.
- **Busca por participante**: `:67-94` também usa lista explícita de colunas; idem.
- **Mensagens**: `:139-171` (`list_messages_in_tx`) já ordena por `created_at`; a contagem usa a mesma semântica temporal.
- **Escrita**: `create_message_in_tx` (`:173-207`) insere e faz `UPDATE dm_conversations SET updated_at = NOW()`. Não há operação de leitura.
- **Trait**: `flora-core/src/traits/repository.rs:251-282` reflete somente as operações atuais; os handlers de DM chamam métodos inerentes de `PgDmRepository`, então a nova operação pode seguir o mesmo padrão sem alterar o trait.

### Rotas e erros

- **Router**: `flora-api/src/routes/dms.rs:235-249`. A rota nova é `POST /{conversation_id}/read`.
- **Listagem**: `list_conversations` (`:252-287`) delega ao repositório e monta `DmConversationSummaryResponse` em `summary_response` (`:290-311`). O campo `unread_count` entra no DTO e no mapeamento.
- **Autorização atual**: todas as rotas de conversa usam `find_for_participant_in_tx` e devolvem `Error::Forbidden` (`403`) quando o ator não participa (`:340-348`, `:391-399`, `:435-443`, `:505-513`). Para `read`, o contrato exige `404` para conversa de outra organização/inexistente e `403` para não-participante da mesma organização; por isso é necessário um lookup por `(organization_id, id)` antes da checagem de participação.
- **Erros**: `Error::MessageNotFound` mapeia para `404` e `Error::Forbidden` para `403` (`flora-core/src/error.rs`); não existe variante genérica de "conversa não encontrada". Para manter a superfície de erro estável, a rota `read` usa `Error::MessageNotFound(conversation_id)` no `404` de conversa ausente/cross-org.
- **Transação**: `finish_tenant_tx` (`:210-226`) preserva o erro e faz rollback; `read` deve marcar somente depois de todas as guardas.

### Frontend

- **Cliente**: `apps/frontend/src/lib/api/dms.ts:32-40` define `DmConversation` sem contagem; `listDms` (`:96-99`) mapeia a resposta; `openDm` (`:101-108`) devolve a conversa aberta. Não há `markDmRead`.
- **Página**: `apps/frontend/src/routes/(app)/dms/+page.svelte` mantém `conversations` e `messages` em `$state` (`:20-22`). `refresh` (`:220-243`) carrega a lista, auto-seleciona a primeira conversa e chama `loadMessages`; `selectConversation` (`:246-253`) tem early-return quando o id já está selecionado. A lista é renderizada em `:379-408`, sem selo.
- **i18n**: `apps/frontend/src/lib/i18n/pt-BR.ts:137-148` tem as chaves `dms.*`; `format` (`i18n/index.ts:6-13`) interpola `{count}`. É necessária uma chave nova para o rótulo acessível do selo (ex.: `dms.unreadCount`).
- **E2E**: `apps/frontend/tests/e2e/seed-flow.e2e.ts:66` limpa `dm_messages`/`dm_conversations` da org Acme no início; o passo `7c` (`:482-510`) já cobre ações do autor. O arquivo tem helper `runSql` e constantes `ACME_ID`, `ALICE_ID` e (verificado no cabeçalho) `BOB_ID`, suficientes para inserir uma mensagem do Bob por SQL sem passar pela sessão de Alice.

### Gate e pisos

- **Workflow**: `.github/workflows/rust.yml:113` roda `run_leg dms contract::dms::db_ 11`.
- **Oráculo**: `scripts/ci/check_gate_integrity.py:45` tem `"dms": 11`; o total é a soma dinâmica dos pisos e hoje é `112`.
- **Documentação**: `AGENTS.md:143` documenta `dms 11` e `112 total`; precisa acompanhar para `17`/`118`.
- **Descoberta**: o oráculo compara o número de testes ignorados descobertos por prefixo `contract::dms::db_` com o piso; os 6 nomes novos devem começar com `db_`.

## Alternativas

1. **Contagem em SQL na listagem + coluna de última leitura por participante (escolhida)** — uma migration pequena, uma subconsulta correlacionada e uma rota de escrita; estado persistido e verificável por contrato, sem realtime.
2. **Contador denormalizado (`unread_count`) na conversa** — exigiria incremento em cada envio e reset na leitura, com risco de divergência sob concorrência e mais pontos de escrita; rejeitada para 1:1 nesta fase.
3. **Calcular no frontend a partir de todas as mensagens** — exigiria carregar o histórico inteiro por conversa e persistir "lido" no cliente (localStorage), sem autoridade entre dispositivos; rejeitada.
4. **Tabela `dm_read_receipts` por mensagem** — granularidade maior que o requisito, custo de escrita e leitura desproporcional para DMs 1:1; fica para uma fatia futura se houver recibo por mensagem.
5. **WebSocket para empurrar contagens** — fora de escopo; a lista é atualizada ao carregar/abrir.

## Riscos técnicos

- **`NOW()` transacional**: `NOW()` é o início da transação; uma mensagem inserida na mesma transação poderia ficar com `created_at` igual ou posterior e continuar "não lida". Usar `clock_timestamp()` na marcação de leitura.
- **Ordem de guardas no `read`**: buscar primeiro por `(organization_id, id)` e devolver `404` quando ausente; depois comparar participação e devolver `403`. Fazer o inverso transformaria cross-org em `403` e violaria o contrato.
- **Colunas novas em `SELECT`/`RETURNING` explícitos**: `find_or_create_in_tx`, `find_for_participant_in_tx` e o novo `find_in_org_in_tx` precisam listar `participant_a_last_read_at`/`participant_b_last_read_at`, senão `FromRow` falha em runtime.
- **Backfill**: preencher as linhas existentes com `NOW()` evita que todo o histórico apareça como não lido após o deploy; conversas novas ficam nulas de propósito.
- **Não lidas do próprio autor**: a subconsulta deve filtrar `m.sender_id = par`, não apenas `created_at`; sem isso, mensagens próprias reapareceriam como não lidas.
- **Selo observável no e2e**: se `refresh` marcasse como lido na auto-seleção, o selo desapareceria antes da asserção. A marcação ocorre apenas em clique explícito (`selectConversation`, inclusive quando o id já está selecionado) e em `openConversation`; `refresh` carrega mensagens sem marcar.
- **Falha de `markDmRead`**: é best-effort; não deve bloquear a leitura das mensagens nem substituir o erro da thread. A contagem local só é zerada após o `204`.
- **Piso divergente**: adicionar 6 testes e atualizar `rust.yml` + `FLOORS` no mesmo commit; o total `118` é derivado da soma.
- **E2E determinístico**: a mensagem do Bob é inserida por SQL com `updated_at` da conversa elevado, para a conversa aparecer no topo; a limpeza inicial de `dm_*` já remove resíduos.
