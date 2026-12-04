# Plan - 152: Total de não lidos na navegação

## Arquivos

1. `flora-core/src/repositories/dm_repository.rs`
   - adicionar, após `mark_read_in_tx`, o método:
     ```rust
     /// Sums the actor's unread peer messages across all conversations in the
     /// organization, through an already tenant-bound transaction executor.
     ///
     /// # Errors
     ///
     /// Returns an error when the query fails.
     pub async fn total_unread_for_user_in_tx(
         executor: &mut PgConnection,
         org_id: Uuid,
         user_id: Uuid,
     ) -> Result<i64> {
         let total = sqlx::query_scalar::<_, i64>(
             "SELECT COALESCE(SUM((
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
               AND (c.participant_a = $2 OR c.participant_b = $2)",
         )
         .bind(org_id)
         .bind(user_id)
         .fetch_one(&mut *executor)
         .await
         .map_err(Error::from_sqlx)?;
         Ok(total)
     }
     ```
   - `COUNT(*)` é `bigint`; `SUM(bigint)` é `numeric` no PostgreSQL, por isso o `::bigint` externo. O predicado é idêntico ao de `list_for_user_in_tx` (`:167-219`); não alterar a listagem, `mark_read_in_tx` ou o trait.
   - não criar migration, índice, coluna ou tabela.

2. `flora-api/src/routes/dms.rs`
   - novo DTO, próximo de `DmConversationListResponse`:
     ```rust
     /// Response for the session user's total unread direct messages.
     #[derive(Debug, Serialize)]
     pub struct DmUnreadCountResponse {
         /// Total peer messages newer than the user's last read, across conversations.
         pub unread_count: i64,
     }
     ```
   - em `create_dms_router` (`:237-252`), registrar a rota estática **antes** das rotas com `/{conversation_id}`:
     ```rust
     .route("/unread-count", get(unread_count))
     ```
   - handler:
     ```rust
     /// `GET /api/v1/dms/unread-count` — Returns the session user's total unread
     /// direct messages across all conversations in the organization.
     async fn unread_count(
         State(state): State<AppState>,
         auth: AuthExtractor,
     ) -> Result<Json<DmUnreadCountResponse>> {
         let org_id = require_org(&auth)?;
         let user_id = auth.user_id;
         let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

         let outcome = async {
             let total = PgDmRepository::total_unread_for_user_in_tx(
                 tenant.executor(),
                 org_id,
                 user_id,
             )
             .await?;
             Ok(Json(DmUnreadCountResponse { unread_count: total }))
         }
         .await;

         finish_tenant_tx(tenant, outcome).await
     }
     ```
   - sem realtime, sem alteração dos handlers existentes, sem novo campo no DTO de listagem.

3. `flora-tests/src/contract/dms.rs`
   - adicionar helper `total_unread(app: Router, token: &str) -> anyhow::Result<i64>` que chama `GET /dms/unread-count` e lê `body["unread_count"].as_i64()`.
   - adicionar 2 testes `#[tokio::test] #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 152)"]`, ambos com prefixo `db_`:
     - `db_dm_total_unread_counts_peer_messages_only` — org única; conversa Alice/Bob (Alice envia 2, Bob envia 1), conversa Bob/Carol (Carol envia 3, Bob envia 1) e conversa Bob/Diana vazia. Bob vê `5`; Alice vê `1`; Diana vê `0`. Prova soma entre conversas, exclusão das próprias e conversa vazia.
     - `db_dm_total_unread_after_read_is_zero` — conversa Alice/Bob; Alice envia 2; Bob vê `2` e Alice vê `0`; Bob envia 1 (Alice passa a ver `1`); Bob faz `POST /dms/{id}/read` e recebe `204`; Bob passa a `0`; Alice continua `1`; repetir o `POST /read` responde `204` e Bob continua `0`. Prova leitura do ator, isolamento e idempotência.
   - usar `Uuid::now_v7()`/emails únicos por teste e os helpers existentes (`db_state`, `seed_org`, `seed_member`, `dms_app`, `authed_json`, `create_dm`, `send_message`).

4. `.github/workflows/rust.yml`
   - `run_leg dms contract::dms::db_ 17` → `19`.

5. `scripts/ci/check_gate_integrity.py`
   - `FLOORS["dms"]` de `17` para `19`; o total passa a `120` pela soma dinâmica (118 + 2).

6. `AGENTS.md`
   - atualizar `dms 17` → `dms 19` e `118 total` → `120 total` na linha de pisos.

7. `README.md`
   - atualizar `118 contracts` → `120 contracts` na descrição do CI.

8. `apps/frontend/src/lib/api/dms.ts`
   - adicionar:
     ```ts
     export async function fetchDmUnreadCount(): Promise<number> {
         const response = await ApiClient.request<{ unread_count: number }>(
             '/api/v1/dms/unread-count'
         );
         return response.unread_count;
     }
     ```
   - nenhuma mudança em `ApiDmConversation`, `DmConversation` ou nas funções existentes.

9. `apps/frontend/src/lib/state/DmUnreadStore.svelte.ts` (novo)
   ```ts
   import { fetchDmUnreadCount } from '../api/dms';

   type ConversationUnread = { unreadCount: number };

   export class DmUnreadStore {
       count = $state(0);
       private sequence = 0;

       setFromConversations(conversations: ConversationUnread[]) {
           this.sequence += 1;
           this.count = conversations.reduce((total, item) => total + item.unreadCount, 0);
       }

       async refresh(fetcher: () => Promise<number> = fetchDmUnreadCount): Promise<boolean> {
           const sequence = ++this.sequence;
           try {
               const count = await fetcher();
               if (sequence !== this.sequence) return false;
               this.count = Math.max(0, count);
               return true;
           } catch {
               return false;
           }
       }

       clear() {
           this.sequence += 1;
           this.count = 0;
       }
   }

   export const dmUnreadStore = new DmUnreadStore();
   ```
   - `setFromConversations`/`clear` invalidam respostas pendentes de `refresh`; falha preserva o valor anterior.

10. `apps/frontend/src/lib/i18n/pt-BR.ts`
    - após `dms.unreadCount` (`:149`), adicionar `'dms.unreadCountTotal': 'Não lidas no total: {count}'`. Nenhuma outra chave muda.

11. `apps/frontend/src/routes/(app)/+layout.svelte`
    - imports: `format` de `$lib/i18n`, `fetchDmUnreadCount` (ou apenas o store, que já tem o default), `dmUnreadStore` de `$lib/state/DmUnreadStore.svelte`.
    - no `$effect` de contexto (`:89-115`), usar a mesma chave já calculada:
      - `if (!key) { ...; dmUnreadStore.clear(); }`
      - no ramo `else if (key !== wsKey) { ...; void dmUnreadStore.refresh().then((ok) => { if (!ok) logger.warn('dms', 'Failed to load unread total'); }); }`
      - isso cobre o mount (primeira chave) e a troca de sessão/organização, sem um segundo `onMount`.
    - no `Button` de DMs (`:183-191`), adicionar `relative` à classe e, quando `key` estiver válido:
      ```svelte
      <Button
          variant="ghost"
          class="relative w-full justify-start {isSidebarOpen ? 'px-3' : 'justify-center px-0'}"
          href="/dms"
          aria-label={isSidebarOpen
              ? undefined
              : dmUnreadStore.count > 0
                  ? `${t['nav.directMessages']} (${format('dms.unreadCountTotal', { count: dmUnreadStore.count })})`
                  : t['nav.directMessages']}
      >
          <MessageCircle class="h-4 w-4 {isSidebarOpen ? 'mr-2' : ''}" />
          {#if isSidebarOpen}<span>{t['nav.directMessages']}</span>{/if}
          {#if dmUnreadStore.count > 0}
              <span
                  role="status"
                  aria-label={format('dms.unreadCountTotal', { count: dmUnreadStore.count })}
                  class="inline-flex h-5 min-w-5 items-center justify-center rounded-full bg-primary px-1.5 text-xs font-medium text-primary-foreground {isSidebarOpen
                      ? 'ml-auto'
                      : 'absolute top-1 right-1'}"
              >{dmUnreadStore.count}</span>
          {/if}
      </Button>
      ```
    - falha de refresh não altera o layout; o selo mantém o último valor.
    - não usar `Badge` para evitar conflito de tipos de `aria-label`/`role`; o span segue os tokens visuais do `Badge` (`bg-primary`, `text-primary-foreground`).

12. `apps/frontend/src/routes/(app)/dms/+page.svelte`
    - importar `dmUnreadStore`.
    - em `refresh`, após `conversations = loadedConversations;` (`:237`), chamar `dmUnreadStore.setFromConversations(conversations);`.
    - em `markConversationRead`, após o `map` que zera `unreadCount` (`:252-254`), chamar `dmUnreadStore.setFromConversations(conversations);` (só no caminho de sucesso; o `catch` permanece não fatal).
    - em `openConversation`, após atualizar `conversations` com a conversa nova (`:283-288`), chamar `dmUnreadStore.setFromConversations(conversations);`.
    - não chamar `refresh` do store a partir da página (evita segunda requisição); `sendMessage` não altera o total.

13. `apps/frontend/tests/e2e/seed-flow.e2e.ts`
    - no passo `7d`, após o `runSql` que insere a mensagem do Bob e antes de navegar para `/dms`:
      1. clicar no link de tarefas, aguardar `/tasks`;
      2. `await page.reload()` e aguardar `/tasks` — prova o selo sem abrir `/dms`;
      3. `const totalUnreadLabel = format('dms.unreadCountTotal', { count: 1 });`
      4. `const sidebarTotal = page.getByLabel(totalUnreadLabel, { exact: true });`
      5. `await expect(sidebarTotal).toBeVisible(); await expect(sidebarTotal).toHaveText('1');`
    - clicar no link de DMs, validar título/lista e o selo por conversa existente; reafirmar `sidebarTotal` visível com `1`.
    - após o clique na linha do Bob e o `POST /read` `204`, validar `await expect(unreadBadge).toHaveCount(0)` **e** `await expect(sidebarTotal).toHaveCount(0)`.
    - manter a espera de 61 s e o reload final; após o reload, validar que ambos os selos continuam ausentes (o layout refaz o fetch e recebe `0`).
    - manter `auditAccessibility` e adicionar captura `18b-dm-nav-unread-total.png` antes do clique, quando `E2E_SCREENSHOT_DIR` estiver definido.
    - a correspondência exata evita colidir com o `aria-label` do botão recolhido, que contém o mesmo texto entre parênteses.

## Estratégia de testes

- **Contratos DB**: cobrem FR-001/FR-002 sem UI — soma entre conversas, exclusão das próprias, conversa vazia/`0`, leitura do ator, isolamento e idempotência.
- **Frontend**: `bun run check`/`build` exercitam o novo módulo e o store; não há teste unitário dedicado porque o padrão existente não cobre stores individualmente.
- **E2E**: prova o fluxo real com fixture SQL (Bob não tem sessão), o selo fora de `/dms`, a sincronização após leitura e a persistência após reload.
- **Gate**: os 2 testes ignorados fecham `dms 19`; `check_gate_integrity.py` deve relatar 12 legs / 120 contratos.

## Autorização e tenancy

`GET /unread-count` usa `require_org` e a query sempre filtra `organization_id = $1` e `(participant_a = $2 OR participant_b = $2)`. Não há parâmetro de usuário/organização vindo do cliente; o ator é `auth.user_id`. A rota é somente leitura, então não há mutação a proteger. Conversas de outra organização não entram na soma porque a cláusula de organização é aplicada antes do `SUM`.

## Ordem de execução

T001 (repositório) → T002 (rota/DTO) → T003 (contratos e pisos) → T004 (store/layout) → T005 (sincronização em `/dms` + e2e) → T006 (evidência/validate/release/converge/ACR).

T004 pode começar em paralelo a T001–T003; T005 depende de T002 e T004.

## Comandos

- `cargo fmt --all -- --check`
- `cargo clippy -p flora-core -p flora-api -p flora-tests --all-targets -- -D warnings`
- `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` (19 contratos)
- `python3 scripts/ci/check_gate_integrity.py` (12 legs / 120 contratos)
- `cd apps/frontend && bun run check`
- `bun run lint`
- `bun run test:unit -- --run --project server`
- `bun run build`
- `CI=1 PGPORT=5432 npx playwright test tests/e2e/seed-flow.e2e.ts` (Postgres 18 limpo + API + preview pelo webServer)
- `python3 scripts/ci/check_deploy_workflows.py`

## Riscos

- **`SUM` retornando `numeric`**: sem `::bigint`, `query_scalar::<_, i64>` falha. Mitigação: cast explícito no SQL.
- **Predicado divergente da listagem**: o total deve usar `sender_id = par` e `created_at > last_read_at`, com `NULL` contando tudo. Mitigação: mesma estrutura da listagem e contrato dedicado.
- **Corrida fetch × `setFromConversations`**: resposta atrasada do layout pode sobrescrever o total novo. Mitigação: sequência no store; `setFromConversations`/`clear` invalidam `refresh` pendente.
- **Selo recolhido**: `aria-label` do botão pode ocultar o selo na árvore de acessibilidade. Mitigação: total incluído no nome do botão e selo com `aria-label` próprio; e2e com correspondência exata.
- **Fetch no lugar errado**: buscar no `onMount` e de novo no `$effect` duplicaria a chamada. Mitigação: usar apenas o `$effect` de contexto existente, que roda no mount e nas trocas.
- **Falha não fatal**: `refresh`/`markDmRead` não podem derrubar a página. Mitigação: `catch` no store/página e `logger.warn` no layout.
- **Piso divergente**: 2 testes + `rust.yml` + `FLOORS` + `AGENTS.md` + `README.md` no mesmo commit; total derivado.
- **E2E instável**: rate limit e DMs residuais. Mitigação: manter a espera de 61 s existente, usar a limpeza inicial de `dm_*` e a mensagem com sufixo único.
- **Escopo indevido**: qualquer migration, polling, realtime ou alteração de schema deve ser rejeitada; a entrega é somente leitura sobre o schema de 151.

## Fora de escopo

Realtime/WebSocket, polling, push/e-mail, badge por conversa (já em 151), recibo visível ao par, anexos, DMs em grupo, mute, arquivamento, mudanças de RBAC, redesign da sidebar e qualquer migration.
