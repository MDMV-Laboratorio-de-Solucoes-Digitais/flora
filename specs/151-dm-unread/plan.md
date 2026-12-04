# Plan - 151: Contagem de não lidos em DMs

## Arquivos

1. `flora-core/src/migrations/sql/20261204000001_dm_read_state.sql` (novo)
   - `ALTER TABLE dm_conversations ADD COLUMN IF NOT EXISTS participant_a_last_read_at TIMESTAMPTZ;`
   - `ALTER TABLE dm_conversations ADD COLUMN IF NOT EXISTS participant_b_last_read_at TIMESTAMPTZ;`
   - `UPDATE dm_conversations SET participant_a_last_read_at = NOW(), participant_b_last_read_at = NOW() WHERE participant_a_last_read_at IS NULL OR participant_b_last_read_at IS NULL;` (backfill das linhas existentes; conversas novas ficam `NULL`).
   - Não criar índice novo: `idx_dm_messages_conversation_created (conversation_id, created_at)` cobre a contagem. Não mexer em `dm_messages`, RLS ou outras tabelas.

2. `flora-core/src/models/dm.rs`
   - em `DmConversation`, adicionar `pub participant_a_last_read_at: Option<DateTime<Utc>>` e `pub participant_b_last_read_at: Option<DateTime<Utc>>`;
   - em `DmConversationSummary`, adicionar `pub unread_count: i64`.
   - Não serializar os campos de leitura em respostas públicas; eles existem para o repositório e rotas internas.

3. `flora-core/src/repositories/dm_repository.rs`
   - atualizar as listas explícitas de colunas de `find_or_create_in_tx` (`RETURNING`) e `find_for_participant_in_tx` (`SELECT`) para incluir `participant_a_last_read_at, participant_b_last_read_at`; sem isso `FromRow` falha;
   - adicionar `find_in_org_in_tx(executor, org_id, conversation_id) -> Result<Option<DmConversation>>` com `WHERE organization_id = $1 AND id = $2` (sem filtro de participante), selecionando as mesmas colunas; é o lookup que distingue `404` de `403` na rota `read`;
   - adicionar `mark_read_in_tx(executor, org_id, conversation_id, user_id) -> Result<bool>`:
     ```sql
     UPDATE dm_conversations
        SET participant_a_last_read_at =
              CASE WHEN participant_a = $3 THEN clock_timestamp() ELSE participant_a_last_read_at END,
            participant_b_last_read_at =
              CASE WHEN participant_b = $3 THEN clock_timestamp() ELSE participant_b_last_read_at END
      WHERE organization_id = $1 AND id = $2 AND (participant_a = $3 OR participant_b = $3)
     ```
     retorna `rows_affected() == 1`; `false` vira erro do chamador (`403`/`404` já tratados antes) ou `Error::MessageNotFound`;
   - em `list_for_user_in_tx`, adicionar a subconsulta correlacionada:
     ```sql
     COALESCE((
         SELECT COUNT(*)
           FROM dm_messages m
          WHERE m.conversation_id = c.id
            AND m.organization_id = c.organization_id
            AND m.sender_id = CASE WHEN c.participant_a = $2 THEN c.participant_b ELSE c.participant_a END
            AND (
                 CASE WHEN c.participant_a = $2 THEN c.participant_a_last_read_at
                      ELSE c.participant_b_last_read_at END IS NULL
                 OR m.created_at > CASE WHEN c.participant_a = $2 THEN c.participant_a_last_read_at
                                        ELSE c.participant_b_last_read_at END
            )
     ), 0)::bigint AS unread_count
     ```
     A contagem é feita só para mensagens do par; mensagens do próprio ator nunca entram. Bind existente `$1 = org`, `$2 = user` é preservado;
   - não alterar o trait `DmRepository` (os handlers usam métodos inerentes, como nas operações atuais).

4. `flora-api/src/routes/dms.rs`
   - em `DmConversationSummaryResponse`, adicionar `pub unread_count: i64`; em `summary_response`, copiar `summary.unread_count`;
   - registrar no router: `.route("/{conversation_id}/read", post(mark_read))`;
   - `mark_read(State, auth, Path(conversation_id)) -> Result<StatusCode>`:
     1. `require_org` → `begin_tenant`;
     2. `PgDmRepository::find_in_org_in_tx(org, conversation_id)`; `None` → `Error::MessageNotFound(conversation_id.to_string())` (`404`, cobre cross-org e inexistente);
     3. se `user_id` não é `participant_a` nem `participant_b` → `Error::Forbidden("Not a conversation participant")` (`403`);
     4. `mark_read_in_tx(org, conversation_id, user_id)`; `false` (corrida de remoção) → `Error::MessageNotFound(conversation_id.to_string())` (`404`); `true` → responder `StatusCode::NO_CONTENT`;
     5. `finish_tenant_tx` para commit/rollback; nenhuma rejeição escreve.
   - não emitir evento de realtime e não alterar os handlers existentes.

5. `flora-tests/src/contract/dms.rs`
   - adicionar 6 testes `#[tokio::test] #[ignore = "requires Postgres; ..."]`, todos com prefixo `db_`, usando os helpers existentes (`db_state`, `seed_org`, `seed_member`, `dms_app`, `authed_json`, `create_dm`, `listed_messages`, `listed_conversations`, `contains_conversation`):
     - `db_dm_unread_counts_peer_messages_only` — Alice envia 2 para Bob; `GET /dms` de Bob devolve `unread_count = 2`; o de Alice devolve `0` (mensagens próprias não contam);
     - `db_dm_unread_null_last_read_counts_all_peer_messages` — conversa recém-criada e vazia: `unread_count = 0`; Bob envia 3: Alice vê `3` (as duas colunas nasceram `NULL`);
     - `db_dm_read_marks_actor_only_and_is_idempotent` — Alice envia 2 e Bob envia 1; Bob lê: `204`, Bob fica `0` e Alice continua `1`; repetir o `POST /read` responde `204` e não muda a contagem de Alice;
     - `db_dm_unread_after_read_counts_only_new_peer_messages` — após Bob ler, Alice envia 1; Bob volta a `1`, e uma mensagem anterior à leitura não ressuscita;
     - `db_dm_read_forbidden_for_non_participant` — Carol (mesma org, fora da conversa) recebe `403` em `POST /read`; as contagens dos participantes não mudam;
     - `db_dm_read_not_found_cross_org_or_unknown` — conversa de outra org e UUID aleatório recebem `404`; nada é alterado.
   - asserções de JSON leem `conversations[i].unread_count` como `i64`; usar `Uuid::now_v7()`/emails únicos por teste.

6. `.github/workflows/rust.yml`
   - `run_leg dms contract::dms::db_ 11` → `17`.

7. `scripts/ci/check_gate_integrity.py`
   - `FLOORS["dms"]` de `11` para `17`; o total passa a `118` pela soma dinâmica.

8. `AGENTS.md`
   - atualizar a linha de pisos de `dms 11`/`112 total` para `dms 17`/`118 total`, em lockstep com o oráculo.

9. `apps/frontend/src/lib/api/dms.ts`
   - `ApiDmConversation` ganha `unread_count: number`; `DmConversation` ganha `unreadCount: number`; `toDmConversation` mapeia;
   - adicionar `markDmRead(conversationId: string): Promise<void>` com `POST` em `/api/v1/dms/{encoded}/read`; `ApiClient.request` já trata `204` como corpo vazio;
   - `openDm` não muda; conversas novas no cliente são montadas com `unreadCount: 0`.

10. `apps/frontend/src/lib/i18n/pt-BR.ts`
    - adicionar `'dms.unreadCount': '{count} não lidas'` (e o tipo derivado acompanha automaticamente).

11. `apps/frontend/src/routes/(app)/dms/+page.svelte`
    - importar `markDmRead`;
    - `loadMessages(id)` passa a retornar `boolean` (sucesso) e continua sem marcar leitura;
    - `markConversationRead(id)`: chama `markDmRead(id)` e, no sucesso, zera `unreadCount` da conversa em `conversations`; falha é não fatal (mantém a contagem, sem banner);
    - `selectConversation`: se `id === selectedConversationId`, chamar `markConversationRead(id)` e retornar (clique explícito no id já selecionado); caso contrário, `setSelectedConversation`, `await loadMessages(id)` e, se retornou `true`, `await markConversationRead(id)`;
    - `openConversation`: após `loadMessages` bem-sucedido, `await markConversationRead(opened.id)`; a conversa nova é criada com `unreadCount: 0`;
    - `refresh` continua auto-selecionando a primeira conversa e chamando `loadMessages` **sem** marcar leitura, para o selo permanecer observável após reload;
    - na lista (`:379-408`), quando `conversation.unreadCount > 0`, renderizar um selo (ex.: `span` com `rounded-full bg-primary px-2 text-xs text-primary-foreground`) com o número e `aria-label={format('dms.unreadCount', { count: conversation.unreadCount })}`; não alterar o layout do restante da linha;
    - nenhuma marcação em `sendMessage` (mensagem própria não gera não lida).

12. `apps/frontend/tests/e2e/seed-flow.e2e.ts`
    - adicionar `7d` após `7c`:
      1. `runSql` insere uma mensagem do Bob (`33333333-…`) na conversa Alice/Bob da org Acme via subselect por `participant_a = LEAST(alice,bob)`/`participant_b = GREATEST(...)`, com conteúdo único (`e2e unread ${suffix}`), e atualiza `dm_conversations.updated_at = clock_timestamp()` para a conversa subir ao topo;
      2. `await page.reload()` (ou `goto('/dms')`); aguardar a linha do Bob e verificar o selo com `getByLabel(format('dms.unreadCount', { count: 1 }))` ou o texto `1`;
      3. clicar na linha do Bob (já selecionada) para disparar `selectConversation` e a marcação; aguardar o selo sumir;
      4. `await page.reload()` e verificar que o selo continua ausente (leitura persistida);
      5. manter a auditoria axe de `/dms` e capturar `18-dm-unread-badge.png` antes do clique (quando `E2E_SCREENSHOT_DIR` estiver definido).

## Estratégia de testes

- **Contratos DB**: cobrem o núcleo (FR-001..FR-004) sem UI: contagem por par, `NULL`/vazio, leitura só do ator + idempotência, nova mensagem pós-leitura, `403` e `404`.
- **Unitário frontend**: o mapeamento `unread_count -> unreadCount` e `markDmRead` são exercitados pelo `bun run check`/`build`; não há teste unitário dedicado a menos que o padrão existente já cubra o módulo.
- **E2E**: prova a integração ponta a ponta com fixture criado por SQL (o Bob não tem sessão no teste) e verifica selo → clique → ausência → persistência.
- **Gate**: os 6 testes ignorados fecham o piso `dms 17`; `check_gate_integrity.py` deve relatar 12 legs / 118 contratos.

## Abordagem de autorização

`read` usa um lookup por `(organization_id, id)` antes de qualquer checagem de participação. Isso produz `404` para conversa de outra organização/inexistente sem revelar se o id existe em outro tenant, e `403` para membro da mesma organização que não é participante. A listagem continua filtrada por participante, então conversas alheias não aparecem. O `UPDATE` final é escopado por organização e participante, de modo que mesmo um erro de ordem não altera a coluna do par.

`clock_timestamp()` é deliberado: `NOW()` é o início da transação e poderia ficar anterior a uma mensagem inserida na mesma transação, deixando-a indevidamente como não lida.

## Ordem de execução

T001 (migration/modelo) → T002 (repositório) → T003 (rotas/DTO) → T004 (6 contratos + pisos/lockstep) → T005 (cliente/UI) → T006 (e2e) → T007 (evidência/validate/release/converge + ACR).

T005 pode começar em paralelo a T001–T004; T006 depende de T005 e da API de T003.

## Comandos

- `cargo fmt --all -- --check`
- `cargo clippy -p flora-core -p flora-api -p flora-tests --all-targets -- -D warnings`
- `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` (17 contratos)
- `python3 scripts/ci/check_gate_integrity.py` (12 legs / 118 contratos)
- `cd apps/frontend && bun run check`
- `bun run lint`
- `bun run test:unit -- --run --project server`
- `bun run build`
- `CI=1 PGPORT=5432 npx playwright test tests/e2e/seed-flow.e2e.ts` (Postgres 18 limpo + API + preview pelo webServer)
- `python3 scripts/ci/check_deploy_workflows.py`

## Riscos

- **Backfill esquecido**: sem o `UPDATE`, todo o histórico existente vira não lido. Mitigação: migration explícita e contrato de `NULL` apenas para conversas novas.
- **`NOW()` em vez de `clock_timestamp()`**: leitura pode ficar antes de mensagens da mesma transação. Mitigação: usar `clock_timestamp()` na marcação.
- **Ordem `403`/`404`**: usar `find_for_participant` antes do lookup por org transformaria cross-org em `403`. Mitigação: `find_in_org_in_tx` primeiro e contrato dedicado.
- **Colunas fora de `SELECT`/`RETURNING`**: `FromRow` falha em runtime. Mitigação: atualizar todas as listas explícitas no mesmo commit.
- **Selo desaparecendo cedo**: marcar na auto-seleção do `refresh` quebra a observabilidade e o e2e. Mitigação: marcar só em clique explícito/`openConversation`.
- **Falha de `markDmRead`**: não pode impedir a leitura. Mitigação: best-effort com contagem preservada em caso de erro.
- **Piso divergente**: 6 testes + `rust.yml` + `FLOORS` + `AGENTS.md` no mesmo commit; total derivado.
- **E2E residual**: a limpeza inicial de `dm_*` já remove resíduos; a mensagem inserida por SQL usa sufixo único e é removida na próxima execução.
- **Acessibilidade do selo**: número sozinho não é rótulo; usar `aria-label` com `format` e manter contraste do token `primary`.

## Fora de escopo

Realtime/WebSocket, recibo visível ao par, badge no menu, push/e-mail, mute, arquivamento, DMs em grupo, anexos, paginação por cursor, mudanças de RBAC e redesign da tela.
