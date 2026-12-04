# Test Roadmap - 151: Contagem de não lidos em DMs

- **Escopo**: FR-001..FR-006.
- **Superfície**: REST `GET /api/v1/dms`, `POST /api/v1/dms/{conversation_id}/read` + UI `/dms`.
- **Pré-condições**:
  - Rust 1.98.1 e `cargo` disponíveis; `PostgreSQL 18` descartável com `uuidv7()` (migrações aplicadas no boot dos contratos).
  - `FLORA_DATABASE__POSTGRES_URL` e `DATABASE_URL` apontando para a mesma instância de teste.
  - `bun` instalado e dependências de `apps/frontend` instaladas; Chromium do Playwright instalado.
  - Worktree `151-dm-unread` sobre `github/dev`, com T001–T006 implementados.
- **Portas**: em CI, API `3000` e preview `4173`. Se estiverem ocupadas localmente, usar portas isoladas e config Playwright temporária (ignorada pelo git), mantendo o PostgreSQL em container isolado.

## Passos

| # | Ação | Esperado | Automatizável | Captura |
|---|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | exit 0, sem diffs | sim | — |
| 2 | `cargo clippy -p flora-core -p flora-api -p flora-tests --all-targets -- -D warnings` | exit 0, sem warnings | sim | — |
| 3 | `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` | 17/17: contagem por par, `NULL`/vazio, leitura do ator + idempotência, nova mensagem pós-leitura, `403`, `404`; fixtures isoladas | sim | log de saída |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | `PASS`, `dms 17`, `all 12 db contract floors intact (118 total)` | sim | log de saída |
| 5 | `cd apps/frontend && bun run check` | 0 erros / 0 warnings (inclui `unread_count`, `markDmRead`) | sim | — |
| 6 | `bun run lint` | Prettier + ESLint limpos | sim | — |
| 7 | `bun run test:unit -- --run --project server` | suíte unitária do server passa | sim | — |
| 8 | `bun run build` | build de produção conclui | sim | — |
| 9 | Smoke alvo: `CI=1 PGPORT=<porta> npx playwright test tests/e2e/seed-flow.e2e.ts` | passo `7d` insere mensagem do Bob, mostra selo `1`, clique marca como lida, reload mantém sem selo; axe em `/dms` sem achados novos | sim | `18-dm-unread-badge.png` |
| 10 | Captura do selo quando `E2E_SCREENSHOT_DIR` estiver definido | selo com contagem `1` visível na linha do Bob antes do clique | manual/script | `18-dm-unread-badge.png` |
| 11 | `python3 scripts/ci/check_deploy_workflows.py` | workflows de deploy válidos | sim | — |
| 12 | Confirmar diff: somente os arquivos do plan | migration apenas aditiva, sem realtime/dependência nova | manual | `git diff --stat` |

## Contratos DB (passo 3)

| Contrato | Cobre |
|---|---|
| `db_dm_unread_counts_peer_messages_only` | Alice envia 2 e Bob vê `2`; Alice vê `0` (próprias não contam) |
| `db_dm_unread_null_last_read_counts_all_peer_messages` | conversa nova/vazia = `0`; após 3 mensagens do par com `last_read_at` `NULL`, contagem `3` |
| `db_dm_read_marks_actor_only_and_is_idempotent` | `POST /read` `204`; ator zera, par mantém; segunda chamada `204` e sem efeito colateral |
| `db_dm_unread_after_read_counts_only_new_peer_messages` | mensagem do par após a leitura conta `1`; mensagens anteriores não ressuscitam |
| `db_dm_read_forbidden_for_non_participant` | Carol (mesma org, fora da conversa) recebe `403`; colunas de leitura inalteradas |
| `db_dm_read_not_found_cross_org_or_unknown` | conversa de outra org e UUID aleatório recebem `404`; nada é alterado |

## Verificações por requisito

- **Listagem de não lidas (FR-002)**: passos 3 e 9. Contrato prova a contagem; e2e prova o selo com valor real.
- **Marcação de leitura (FR-003)**: passos 3 e 9. Contrato prova `204`, isolamento e idempotência; e2e prova o clique e a persistência.
- **Isolamento do ator (FR-003/FR-004)**: passo 3 (`db_dm_read_marks_actor_only_and_is_idempotent`, `db_dm_read_forbidden_for_non_participant`); o `POST /read` de um participante não altera a contagem do outro.
- **Cross-org `404` (FR-004)**: `db_dm_read_not_found_cross_org_or_unknown`.
- **Sem realtime / sem regressão**: passos 5–8; nenhum WebSocket é adicionado e a lista continua recarregando por `GET`.

## E2E (passo 9)

- **Fixture**: após o passo `7c`, `runSql` insere uma mensagem do Bob (`33333333-3333-3333-3333-333333333333`) na conversa Alice/Bob da org Acme por subselect `participant_a = LEAST(alice,bob)` / `participant_b = GREATEST(alice,bob)`, com conteúdo único `e2e unread <suffix>`, e atualiza `dm_conversations.updated_at = clock_timestamp()` para a conversa subir ao topo.
- **Selo**: `page.reload()` (ou `goto('/dms')`) e assertiva do selo `1` na linha do Bob via `getByLabel(format('dms.unreadCount', { count: 1 }))` (ou texto `1` escopado à linha).
- **Marcação**: clique na linha do Bob — que já está selecionada, exercitando o caminho "mesmo id marca" — e assertiva de que o selo some.
- **Persistência**: novo `reload` e assertiva de que o selo continua ausente; a limpeza inicial de `dm_*` (`seed-flow.e2e.ts:66`) garante que a próxima execução comece sem resíduos.
- **Acessibilidade**: `auditAccessibility(page, '/dms (unread badge)')` após o selo aparecer; captura `18-dm-unread-badge.png` antes do clique.

## Critérios de falha

- `unread_count` contando mensagens do próprio ator → FAIL de FR-002;
- `last_read_at` nulo resultando em `0` para conversa com mensagens do par → FAIL de FR-002/edge case;
- `POST /read` alterando as duas colunas ou a contagem do par → FAIL de FR-003;
- `POST /read` de não-participante retornando `204` (ou cross-org retornando `403`) → FAIL de FR-004;
- piso `dms` diferente de 17 ou total diferente de 118 → FAIL de FR-006;
- selo ausente na lista ou marcação disparando na auto-seleção do `refresh` → FAIL de FR-005;
- selo não desaparecendo após o clique ou reaparecendo após reload → FAIL de FR-005;
- qualquer realtime, dependência nova ou alteração fora da migration aditiva → escopo violado;
- e2e instável por DMs residuais → FAIL de determinismo.

## Limpeza e rollback

- O PostgreSQL é descartável; o e2e limpa `dm_messages`/`dm_conversations` da org Acme no início e a mensagem inserida no `7d` some na execução seguinte.
- Os contratos usam `Uuid::now_v7()`/emails únicos por teste; nenhum dado de produção é tocado.
- **Rollback de código**: revert do merge em `dev`; rotas, DTO e UI voltam ao estado anterior sem dados a migrar.
- **Rollback de schema**: a migration é aditiva; reverter exige `DROP COLUMN participant_a_last_read_at, participant_b_last_read_at` em janela própria, preservando `dm_conversations`/`dm_messages`. Como o código anterior ignora as colunas, o revert de código não depende do rollback de schema imediato.
