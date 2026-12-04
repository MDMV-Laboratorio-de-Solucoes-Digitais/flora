# Evidence — 151: Contagem de não lidos em DMs

**Data/hora**: 2026-12-04 · **Base**: `github/dev@6512957` · **Commit**: `3390ad47df` · **Branch**: `feature/151-dm-unread` · **Worktree**: `.specify/queue/worktrees/151-dm-unread`.

**Ambiente local**: PostgreSQL 18 isolado, API em `3000` e preview de produção; config Playwright temporária (não commitada) em `apps/frontend/node_modules/`, ignorada pelo git. Capturas ficam em `.specify/validations/151-dm-unread/captures/`, também ignoradas pelo git (`.gitignore:179`) — anexar ao PR, nunca commitar.

| # | Ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | exit 0, sem diffs | PASS | — |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | 0 errors após corrigir 11 warnings de `unused_result` e o lint de nome booleano (renomeado `didLoadMessages`) | PASS | — |
| 3 | `cargo test --workspace` | **148 passed / 119 ignored** (13 suites) | PASS | — |
| 4 | `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` | **17 passed** (32.9s) | PASS | — |
| 5 | `cargo test -p flora-tests -- --ignored --test-threads=1` | **118 passed** (337.5s, full DB) | PASS | — |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | `PASS`, 12 legs / **118** contratos | PASS | — |
| 7 | `python3 scripts/ci/check_deploy_workflows.py` | `PASS` | PASS | — |
| 8 | `cd apps/frontend && bun run check` | `COMPLETED 4920 FILES 0 ERRORS 0 WARNINGS` | PASS | — |
| 9 | `bun run lint` | Prettier limpo após formatação; ESLint sem issues | PASS | — |
| 10 | `bun run test:unit -- --run --project server` | 26 arquivos / 117 testes | PASS | — |
| 11 | `bun run build` | SSR + client ok | PASS | — |
| 12 | Playwright alvo (`seed.setup` + `seed-flow`) | **2 passed** (9.8m); smoke `seed-flow` em 4.5m | PASS | — |
| 12a | Passo `7d`: mensagem do Bob por SQL, reload, selo `1`, clique, reload | selo `1` visível após reload; clique na conversa já selecionada dispara `POST /read` `204` e some o selo; reload confirma persistência | PASS | `18-dm-unread-badge.png` |
| 12b | `auditAccessibility(page, '/dms (unread badge)')` | `WCAG 2.2 AA em /dms (unread badge): sem achados` | PASS | — |
| 13 | Captura do selo com `E2E_SCREENSHOT_DIR` definido | selo `1` na linha do Bob antes do clique | PASS | `18-dm-unread-badge.png` |

## Cobertura por requisito

| Requisito | Evidência |
|---|---|
| FR-001 (migration aditiva + backfill `NOW()`, novas `NULL`) | `flora-core/src/migrations/sql/20261204000001_dm_read_state.sql`; contratos `db_dm_unread_null_last_read_counts_all_peer_messages`; migration aplicada no boot dos contratos DB (passos 4–5) |
| FR-002 (`unread_count` só do par após `last_read_at`; `NULL` conta tudo) | `list_for_user_in_tx` (subconsulta por par); `db_dm_unread_counts_peer_messages_only`, `..._null_last_read...`, `..._after_read...`; e2e 7d com selo `1` |
| FR-003 (`POST /read` `204`, só o ator, idempotente, `clock_timestamp()`) | `mark_read_in_tx`; `db_dm_read_marks_actor_only_and_is_idempotent`; asserção de `204` no e2e (passo 12a) |
| FR-004 (`404` org/id antes de `403` de participante; rejeição sem mutação) | `find_in_org_in_tx` + handler `mark_read`; `db_dm_read_forbidden_for_non_participant`, `db_dm_read_not_found_cross_org_or_unknown` |
| FR-005 (selo acessível, marcação em clique explícito, `refresh` não marca, falha não fatal) | `dms/+page.svelte` (`markConversationRead`, `didLoadMessages`, badge com `aria-label`), `dms.ts` (`unreadCount`, `markDmRead`); `check`/`lint`/`build`; e2e 7d + axe |
| FR-006 (6 contratos, piso `dms 17`, total 118, e2e, sem realtime) | `contract/dms.rs` (6 testes novos); `.github/workflows/rust.yml` `dms 17`; `check_gate_integrity.py` PASS 12/118; e2e 7d; nenhum WebSocket/evento novo |

## Notas

- 6 contratos DB novos: contagem só do par, `NULL`/conversa vazia, leitura só do ator + idempotência, nova mensagem após leitura, `403` de não-participante e `404` cross-org/inexistente. Piso `dms 11 -> 17`; total `112 -> 118`.
- O e2e insere a mensagem do Bob (`33333333-…`) por `runSql` na conversa Alice/Bob da org Acme via subselect por `LEAST/GREATEST(participant_a, participant_b)`, eleva `dm_conversations.updated_at = clock_timestamp()` e usa conteúdo único `e2e unread <suffix>`; a limpeza inicial de `dm_*` mantém reexecuções determinísticas.
- A marcação usa `clock_timestamp()` (não `NOW()` transacional) para que uma mensagem inserida na mesma transação não fique indevidamente não lida.
- `test.setTimeout` do alvo foi elevado de 180s para 420s; o passo `7d`, o reload final e o axe excedem 180s. O smoke rápido também excede o limite geral de 100 req/60s, então há uma espera de 61s antes do reload final; nenhuma asserção foi removida.
- `[EV]` no head `be4e2a04`: CI `e2e-browser` pass (7m0/7m11), incluindo `/dms (unread badge)` e o reload persistido. O commit de docs seguinte é `[NV]` até o novo run.
- Sem realtime, sem recibo ao par, sem dependência nova; `unread_count` é campo aditivo da listagem.
- **ACR independente**: `ACR151` revisou `3390ad47df` em contexto limpo; **correct**, sem blockers. Advisory P3: `aria-label` em span sem role e watermark em corrida de commit; não bloqueiam.
- **[NV]**: CI remoto no head do PR, promoção `dev -> main` e deploy.
