# Test Roadmap - 152: Total de não lidos na navegação

- **Escopo**: FR-001..FR-008.
- **Superfície**: REST `GET /api/v1/dms/unread-count` + store `DmUnreadStore` + selo na sidebar + sincronização em `/dms`.
- **Pré-condições**:
  - Rust 1.98.1 e `cargo` disponíveis; `PostgreSQL 18` descartável com `uuidv7()` (migrações aplicadas no boot dos contratos).
  - `FLORA_DATABASE__POSTGRES_URL` e `DATABASE_URL` apontando para a mesma instância de teste.
  - `bun` instalado e dependências de `apps/frontend` instaladas; Chromium do Playwright instalado.
  - Worktree `152-dm-nav-unread` sobre `github/dev`, com T001–T005 implementados.
- **Portas**: em CI, API `3000` e preview `4173`. Se estiverem ocupadas localmente, usar portas isoladas e config Playwright temporária (ignorada pelo git), mantendo o PostgreSQL em container isolado.

## Passos

| # | Ação | Esperado | Automatizável | Captura |
|---|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | exit 0, sem diffs | sim | — |
| 2 | `cargo clippy -p flora-core -p flora-api -p flora-tests --all-targets -- -D warnings` | exit 0, sem warnings | sim | — |
| 3 | `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` | 19/19: 17 existentes + total entre conversas + total zero após leitura; fixtures isoladas | sim | log de saída |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | `PASS`, `dms 19`, `all 12 db contract floors intact (120 total)` | sim | log de saída |
| 5 | `cd apps/frontend && bun run check` | 0 erros / 0 warnings (inclui store, `fetchDmUnreadCount`, `dms.unreadCountTotal`) | sim | — |
| 6 | `bun run lint` | Prettier + ESLint limpos | sim | — |
| 7 | `bun run test:unit -- --run --project server` | suíte unitária do server passa | sim | — |
| 8 | `bun run build` | build de produção conclui | sim | — |
| 9 | Smoke alvo: `CI=1 PGPORT=<porta> npx playwright test tests/e2e/seed-flow.e2e.ts` | passo `7d` insere mensagem do Bob; reload em `/tasks` mostra selo total `1` fora de `/dms`; `/dms` mantém o selo; clique na conversa `204` remove selo total e por conversa; reload final mantém ambos ausentes; axe sem achados novos | sim | `18b-dm-nav-unread-total.png` |
| 10 | Captura do selo quando `E2E_SCREENSHOT_DIR` estiver definido | selo total `1` visível na sidebar em `/tasks` antes do clique | manual/script | `18b-dm-nav-unread-total.png` |
| 11 | `python3 scripts/ci/check_deploy_workflows.py` | workflows de deploy válidos | sim | — |
| 12 | Confirmar diff: somente os arquivos do plan | sem migration, sem realtime, sem dependência nova | manual | `git diff --stat` |

## Contratos DB (passo 3)

| Contrato | Cobre |
|---|---|
| `db_dm_total_unread_counts_peer_messages_only` | duas conversas (Alice/Bob e Bob/Carol) + conversa vazia (Bob/Diana): Bob vê `5` (2 de Alice + 3 de Carol), Alice vê `1` (mensagem do Bob), Diana vê `0`; próprias excluídas |
| `db_dm_total_unread_after_read_is_zero` | Bob tem `2` de Alice; após `POST /read` `204`, Bob vê `0` e Alice continua com o total dela; segunda chamada `204` mantém `0` |

## Verificações por requisito

- **Endpoint e soma (FR-001/FR-002)**: passos 3 e 9. Contrato prova a soma entre conversas e a exclusão das próprias; e2e prova o valor real no selo.
- **Rota estática e DTO (FR-003)**: passo 3 (GET autenticado) + inspeção do router; nenhum campo além de `unread_count`.
- **Store e estado (FR-004)**: passos 5, 6, 8 e 9. `check`/`build` compilam o store; o e2e prova a atualização após leitura sem recarregar.
- **Selo acessível (FR-005)**: passo 9. Selo fora de `/dms`, sidebar aberta; o `aria-label` recolhido é coberto pelo padrão existente e pela correspondência exata.
- **Sincronização em `/dms` (FR-006)**: passo 9. Clique na conversa dispara `markConversationRead`; selo total e por conversa somem; reload mantém.
- **i18n (FR-007)**: passos 5 e 9. `getByLabel` usa `format('dms.unreadCountTotal', { count: 1 })`.
- **Contratos/pisos/e2e (FR-008)**: passos 3, 4 e 9. Gate relata `dms 19`/`120`.
- **Sem migration/realtime**: passo 12 e revisão do diff; nenhum `ALTER`, WebSocket, polling ou dependência nova.

## E2E (passo 9)

- **Fixture**: no passo `7d` existente, `runSql` insere uma mensagem do Bob (`33333333-…`) na conversa Alice/Bob da org Acme por subselect `participant_a = LEAST(alice,bob)`/`participant_b = GREATEST(...)`, com conteúdo único `e2e unread <suffix>`, e atualiza `dm_conversations.updated_at = clock_timestamp()`.
- **Selo fora de `/dms`**: clicar em tarefas, aguardar `/tasks`, `page.reload()`; assertiva de `page.getByLabel(format('dms.unreadCountTotal', { count: 1 }), { exact: true })` visível e com texto `1`.
- **Selo em `/dms`**: clicar no link de DMs, validar título e linha do Bob; reafirmar o selo total e o selo por conversa (`dms.unreadCount`).
- **Leitura**: clique na linha do Bob (já selecionada) dispara `selectConversation`/`markConversationRead`; aguardar `POST /dms/{id}/read` `204`; assertiva de que o selo total e o selo por conversa têm contagem `0`.
- **Persistência**: manter as esperas de 61 s por rate limit (7c, `/tasks` e reload final) e recarregar `/dms`; assertiva de que ambos os selos continuam ausentes (layout refaz o fetch e recebe `0`).
- **Acessibilidade**: `auditAccessibility(page, '/dms (nav unread total)')` após o selo aparecer; captura `18b-dm-nav-unread-total.png` antes do clique.
- **Limpeza**: a limpeza inicial de `dm_*` (`seed-flow.e2e.ts:65-67`) remove resíduos; a mensagem do passo `7d` some na execução seguinte.

## Critérios de falha

- total contando mensagens do próprio ator → FAIL de FR-001/FR-002;
- total zerado para conversa com `last_read_at` nulo e mensagens do par → FAIL de FR-001;
- total somando apenas uma conversa ou ignorando conversas sem mensagens → FAIL de FR-001;
- rota `/unread-count` respondendo com campos extras ou sem auth/org → FAIL de FR-001/FR-003;
- store sobrescrevendo um total mais novo com resposta atrasada → FAIL de FR-004;
- selo ausente fora de `/dms`, ou presente com `count = 0` → FAIL de FR-005;
- selo total não sumindo após o `204` ou reaparecendo após reload → FAIL de FR-006;
- falha de fetch/marcação derrubando a página ou escondendo mensagens → FAIL de FR-005/FR-006;
- piso `dms` diferente de 19 ou total diferente de 120 → FAIL de FR-008;
- qualquer migration, realtime, polling, dependência nova ou alteração fora do plan → escopo violado;
- e2e instável por DMs residuais ou rate limit → FAIL de determinismo.

## Limpeza e rollback

- O PostgreSQL é descartável; o e2e limpa `dm_messages`/`dm_conversations` da org Acme no início e a mensagem semeada no `7d` some na execução seguinte.
- Os contratos usam `Uuid::now_v7()`/emails únicos por teste; nenhum dado de produção é tocado.
- **Rollback de código**: revert do merge em `dev`; rota, DTO, store, selo e sincronização voltam ao estado anterior.
- **Rollback de dados/schema**: não aplicável — a entrega não cria migration nem altera dados persistidos; a leitura já existente (151) permanece como estava.
