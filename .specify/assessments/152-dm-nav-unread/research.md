# Research - 152: Total de não lidos na navegação

- **Slug**: `152-dm-nav-unread` · **Criado**: 2026-12-04
- **Pesquisa externa**: não necessária. `COUNT`/`SUM`, `COALESCE` e `TIMESTAMPTZ` já são usados no repositório; o único cuidado novo é o tipo de retorno de `SUM(bigint)` no PostgreSQL (`numeric`), resolvido com cast explícito para `bigint`.

## Evidência local

### Estado entregue pelo ciclo 151

- **Migration**: `flora-core/src/migrations/sql/20261204000001_dm_read_state.sql:6-14` adiciona `participant_a_last_read_at`/`participant_b_last_read_at` (`TIMESTAMPTZ` nulos) e faz backfill das linhas existentes com `NOW()`. Nenhuma migration nova é necessária para o total.
- **Modelo**: `flora-core/src/models/dm.rs:14-30` define `DmConversation` com as duas colunas de leitura; `:32-53` define `DmConversationSummary` com `unread_count: i64`. O total não exige campo novo em modelo.
- **Listagem**: `flora-core/src/repositories/dm_repository.rs:167-219` calcula `unread_count` por conversa com `COALESCE((SELECT COUNT(*) ...), 0)::bigint`, filtrando `m.sender_id = par`, `m.organization_id = c.organization_id` e `m.created_at > last_read_at do ator` (ou `last_read_at` nulo).
- **Leitura**: `flora-core/src/repositories/dm_repository.rs:133-166` (`mark_read_in_tx`) atualiza apenas a coluna do ator com `clock_timestamp()` e é escopado por `(organization_id, id, participante)`.
- **Rota**: `flora-api/src/routes/dms.rs:237-252` registra `GET/POST /`, `GET/POST /{conversation_id}/messages`, `POST /{conversation_id}/read` e `PATCH/DELETE /{conversation_id}/messages/{message_id}`. Não existe rota nua `/{conversation_id}`; ainda assim a rota estática será registrada primeiro.
- **DTO**: `flora-api/src/routes/dms.rs:60-77` (`DmConversationSummaryResponse`) já serializa `unread_count` por conversa.

### Onde o total se encaixa

- **Repositório**: `list_for_user_in_tx` percorre as conversas uma vez; para o total há duas opções:
  1. somar `u.unread_count` em memória após a listagem — exigiria carregar todas as conversas e depender do path da UI;
  2. uma query agregada própria — menor resposta, uma ida ao banco, mesmo predicado.
  A opção 2 é a escolhida: `total_unread_for_user_in_tx(executor, org_id, user_id) -> Result<i64>` com `sqlx::query_scalar`.
- **Query proposta**:
  ```sql
  SELECT COALESCE(SUM((
      SELECT COUNT(*)
      FROM dm_messages m
      WHERE m.conversation_id = c.id
        AND m.organization_id = c.organization_id
        AND m.sender_id = CASE WHEN c.participant_a = $2
                               THEN c.participant_b
                               ELSE c.participant_a END
        AND (
            CASE WHEN c.participant_a = $2
                 THEN c.participant_a_last_read_at
                 ELSE c.participant_b_last_read_at END IS NULL
            OR m.created_at > CASE WHEN c.participant_a = $2
                                   THEN c.participant_a_last_read_at
                                   ELSE c.participant_b_last_read_at END
        )
  )), 0)::bigint
  FROM dm_conversations c
  WHERE c.organization_id = $1
    AND (c.participant_a = $2 OR c.participant_b = $2)
  ```
  `COUNT(*)` devolve `bigint`; `SUM(bigint)` devolve `numeric`, daí o `::bigint` externo. O índice `idx_dm_messages_conversation_created (conversation_id, created_at)` cobre a subconsulta; nenhum índice novo é necessário.
- **Rota**: `GET /unread-count`, handler `unread_count(State, AuthExtractor) -> Result<Json<DmUnreadCountResponse>>`, usando `require_org`, `begin_tenant`, `finish_tenant_tx`. Resposta `{ "unread_count": i64 }`.
- **Ordem de rotas**: em Axum 0.8/matchit, segmentos estáticos têm precedência sobre dinâmicos; registrar `/unread-count` antes de `/{conversation_id}/...` documenta a intenção e evita regressão se uma rota nua for adicionada depois.

### Frontend

- **Store existente**: `apps/frontend/src/lib/state/NotificationStore.svelte.ts:1-70` mostra o padrão de classe com `$state`, `clear()` e sequência de carregamento. `FileStore.svelte.ts:1-24` mostra o padrão mínimo de store compartilhada com instância exportada.
- **Layout**: `apps/frontend/src/routes/(app)/+layout.svelte:76-79` tem `onMount`; `:89-115` tem `$effect` que deriva a chave `token|organizationId` e já limpa/recarrega notificações. O selo de DMs pode montar na mesma chave, sem novo ciclo de vida.
- **Item de DMs**: `+layout.svelte:183-191` — `Button` com `href="/dms"`, `MessageCircle`, texto condicional a `isSidebarOpen` e `aria-label` só no modo recolhido. O selo entra como filho do botão, com `ml-auto` quando aberto e posicionamento absoluto quando recolhido.
- **Página**: `apps/frontend/src/routes/(app)/dms/+page.svelte:232-247` (`refresh`) atribui `conversations`; `:249-257` (`markConversationRead`) zera `unreadCount` local após o `204`; `:259-268` (`selectConversation`) e `:270-296` (`openConversation`) chamam a marcação. Esses são os três pontos de sincronização do total.
- **Cliente**: `apps/frontend/src/lib/api/dms.ts:99-110` concentra as chamadas REST; falta a função do total. `ApiClient.request` já devolve o JSON e trata `204` como corpo vazio.
- **i18n**: `apps/frontend/src/lib/i18n/pt-BR.ts:149` tem `dms.unreadCount` (por conversa). A chave do total será `dms.unreadCountTotal`; `format` (`apps/frontend/src/lib/i18n/index.ts:6-13`) interpola `{count}`.

### E2E e gate

- **Passo 7d atual**: `apps/frontend/tests/e2e/seed-flow.e2e.ts:505-555` insere mensagem do Bob por `runSql`, recarrega a rota de DMs, valida o selo por conversa `1`, clica na linha do Bob, espera `POST .../read` `204`, valida a ausência do selo e, após reload com espera de rate limit, confirma a persistência. O novo total pode ser validado no mesmo passo, com um reload em `/tasks` para provar o selo fora de `/dms`.
- **Fixtures**: o cabeçalho do e2e (`:10-23`) tem `ACME_ID`, `ALICE_ID`, `runSql`; `bobId` é resolvido no corpo do teste antes de `7c`.
- **Gate**: `.github/workflows/rust.yml:113` fixa `run_leg dms contract::dms::db_ 17`; `scripts/ci/check_gate_integrity.py:45` fixa `"dms": 17`; o total é a soma dinâmica (`118`). `AGENTS.md:143` documenta `dms 17`/`118 total`; `README.md:72` documenta `118 contracts`. Os dois contratos novos começam com `db_` e entram no filtro.

## Alternativas

1. **Endpoint agregado + store compartilhada (escolhida)** — uma query, uma rota, um store; o layout não precisa baixar a lista inteira de conversas nem duplicar a regra de contagem no cliente. A página `/dms` sincroniza o store com os dados que já carregou.
2. **Somar `unread_count` de `GET /dms` no layout** — evitaria rota nova, mas obrigaria a sidebar a baixar todas as conversas e o payload de resumos só para um número; também acoplaria o layout ao contrato de listagem. Rejeitada.
3. **Polling periódico no layout** — atualizaria sem interação, mas cria tráfego e temporização não determinística, além de flertar com realtime fora de escopo. Rejeitada.
4. **WebSocket/evento de contagem** — fora do escopo do ciclo (sem realtime); a atualização ao abrir/ler já cobre o fluxo. Rejeitada.
5. **Contador denormalizado em `dm_conversations`** — exigiria manter soma/atualização em cada envio, edição e leitura, com risco de divergência; a query agregada é suficiente para o volume 1:1. Rejeitada.

## Riscos técnicos

- **Tipo de `SUM`**: `SUM(bigint)` retorna `numeric`; sem cast, `query_scalar::<_, i64>` falha em runtime. Mitigação: `COALESCE(SUM(...), 0)::bigint`.
- **Duplicação da regra de contagem**: a subconsulta do total repete o predicado da listagem. Mitigação: manter a mesma estrutura `sender_id = par` + `last_read_at` e cobrir com contrato; extrair SQL compartilhado não é possível sem `sqlx::QueryBuilder` e aumentaria a superfície.
- **Corrida entre fetch do layout e `setFromConversations`**: um `refresh` iniciado no mount pode resolver depois da sincronização da página e sobrescrever o total. Mitigação: `setFromConversations` e `clear` incrementam a sequência do store, invalidando respostas antigas; `refresh` só aplica se a sequência não mudou.
- **Selo recolhido**: o `Button` recolhido tem `aria-label` próprio; um selo interno pode ficar fora da árvore de acessibilidade. Mitigação: incluir o total no `aria-label` do botão quando recolhido e manter o selo com `aria-label` próprio (o e2e usa correspondência exata para não colidir).
- **Duas fontes no layout**: o `$effect` de contexto já cuida de notificações; adicionar a busca de DMs no mesmo efeito evita um segundo `onMount` e garante limpeza ao perder sessão/organização. A falha é capturada e logada como `warn`, sem bloquear a navegação.
- **Rate limit do e2e**: um reload adicional em `/tasks` consome poucas requisições; a espera de 61 s antes do reload final já existe e permanece. A asserção do total deve ocorrer antes do clique e novamente após o `204`.
- **Piso divergente**: 2 testes + `rust.yml` + `FLOORS` + `AGENTS.md` + `README.md` no mesmo commit; total `120` derivado da soma.
- **Sem migration**: qualquer tentativa de adicionar coluna/índice seria escopo indevido; a entrega reutiliza o schema de 151.
