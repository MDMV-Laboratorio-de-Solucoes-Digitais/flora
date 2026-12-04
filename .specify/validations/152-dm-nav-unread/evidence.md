# Evidence — 152: Total de não lidos na navegação

**Data/hora**: 2026-12-04 · **Base**: `github/dev@dda6d2b5` · **Commit**: `da2f303224` · **Branch**: `feature/152-dm-nav-unread` · **Worktree**: `.specify/queue/worktrees/152-dm-nav-unread`.

**Ambiente local**: PostgreSQL 18 isolado, API em `3000` e preview de produção; config Playwright temporária (não commitada) em `apps/frontend/node_modules/`, ignorada pelo git. Capturas ficam em `.specify/validations/152-dm-nav-unread/captures/`, também ignoradas pelo git — anexar ao PR, nunca commitar.

| # | Ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | exit 0, sem diffs | PASS | — |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | 0 errors | PASS | — |
| 3 | `cargo test --workspace` | **148 passed / 121 ignored** (13 suites; +2 ignorados de 152) | PASS | — |
| 4 | `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` | **19 passed** (37.9s) | PASS | — |
| 5 | `cargo test -p flora-tests -- --ignored --test-threads=1` | **120 passed** (607s, full DB) | PASS | — |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | `PASS`, 12 legs / **120** contratos; `dms 19` | PASS | — |
| 7 | `python3 scripts/ci/check_deploy_workflows.py` | `PASS` | PASS | — |
| 8 | `cd apps/frontend && bun run check` | `COMPLETED 4921 FILES 0 ERRORS 0 WARNINGS` | PASS | — |
| 9 | `bun run lint` | Prettier + ESLint limpos | PASS | — |
| 10 | `bun run test:unit -- --run --project server` | 26 arquivos / 117 testes | PASS | — |
| 11 | `bun run build` | SSR + client ok | PASS | — |
| 12 | Playwright alvo (`seed.setup` + `seed-flow`) | **não executado localmente nesta rodada**; CI remoto no head do PR é `[NV]` | `[NV]` | `18b-dm-nav-unread-total.png` (planejada) |
| 12a | Passo `7d`: mensagem do Bob por SQL, reload em `/tasks`, selo, clique, reload final | o alvo cobre selo total `1` fora de `/dms`, presença em `/dms`, `204` no clique, ausência do selo total e por conversa, e persistência após reload; captura `18b-dm-nav-unread-total.png` | `[NV]` local | `18b-dm-nav-unread-total.png` |
| 12b | `auditAccessibility(page, '/dms (unread badge)')` | mantido no fluxo; execução final `[NV]` | `[NV]` | — |

**Notas de execução do e2e**: o alvo usa `test.setTimeout(420_000)` e o smoke tem três esperas de `61_000 ms` — antes do passo 7c, antes do reload em `/tasks` e antes do reload final de persistência — para permanecer dentro do bucket geral de `100 req/60 s`. Nenhuma asserção foi removida.

## Cobertura por requisito

| Requisito | Evidência |
|---|---|
| FR-001 (endpoint autenticado/escopado, `{unread_count}`, soma do par pós-leitura) | `flora-api/src/routes/dms.rs` `unread_count` + `DmUnreadCountResponse`; contratos `db_dm_total_unread_counts_peer_messages_only`, `db_dm_total_unread_after_read_is_zero`; passos 4–5 |
| FR-002 (query agregada única no repositório, `::bigint`, sem migration) | `total_unread_for_user_in_tx` em `flora-core/src/repositories/dm_repository.rs`; nenhuma migration/coluna/índice no diff; passos 4–5 |
| FR-003 (rota estática antes das dinâmicas, DTO mínimo, `begin_tenant`/`finish_tenant_tx`) | `.route("/unread-count", get(unread_count))` registrada antes de `/{conversation_id}`; DTO serializa apenas `unread_count`; passos 2 e 4 |
| FR-004 (store única, `count`/`refresh`/`setFromConversations`, sequência, falha não fatal) | `apps/frontend/src/lib/state/DmUnreadStore.svelte.ts` (contador `sequence` invalida respostas antigas; `refresh` captura erro); passos 8–11 |
| FR-005 (selo aberto/recolhido, fetch no `$effect` de contexto, `warn`, falha não fatal) | `(app)/+layout.svelte` limpa ao perder contexto, busca em mount/troca de sessão e renderiza `role="status"` com `aria-label`; `aria-label` recolhido inclui o total; passos 8–11 |
| FR-006 (sincronização após `refresh`/read/open, `sendMessage` sem efeito) | `dms/+page.svelte` chama `setFromConversations` após `refresh`, `markConversationRead` e `openConversation`; `sendMessage` inalterado; passo 8/11 |
| FR-007 (i18n `dms.unreadCountTotal`) | `apps/frontend/src/lib/i18n/pt-BR.ts:150`; passo 8 |
| FR-008 (2 contratos, piso `dms 19`, total 120, e2e, sem realtime) | `contract/dms.rs` (2 testes novos); `rust.yml` `dms 19`; `FLOORS["dms"] = 19`; `AGENTS.md`/`README.md` em 19/120; gate PASS 12/120; e2e `[NV]`; nenhum WebSocket/polling/dependência nova |

## Notas

- 2 contratos DB novos: `db_dm_total_unread_counts_peer_messages_only` (soma entre conversas, exclusão das próprias, conversa vazia `0`) e `db_dm_total_unread_after_read_is_zero` (`204` zera só o ator, idempotente, par inalterado). Piso `dms 17 -> 19`; total `118 -> 120`.
- O e2e estende o passo `7d` existente: `runSql` insere a mensagem do Bob (`33333333-…`) na conversa Alice/Bob da org Acme, eleva `dm_conversations.updated_at = clock_timestamp()` e usa conteúdo único `e2e unread <suffix>`; a limpeza inicial de `dm_*` mantém reexecuções determinísticas.
- Sem migration: a entrega é somente leitura sobre o schema de 151 (`participant_*_last_read_at`, `idx_dm_messages_conversation_created`).
- Nenhum arquivo fora do plano foi alterado; nenhuma dependência nova.

- **CI `[EV]`**: head `b66a2968` — required + `e2e-browser` (9m03/8m39) verdes.
