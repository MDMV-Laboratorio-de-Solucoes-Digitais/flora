# Validate - 151: Contagem de não lidos em DMs

- **Data**: 2026-12-04 · **Veredito**: go
- **Status**: PASS local; ACR independente `correct`; `[NV]` CI remoto no head do PR, promoção `dev -> main` e deploy.
- **Escopo**: FR-001..FR-006 (migration/backfill, contagem por par, `POST /read`, autorização `404`/`403`, selo e marcação na UI, 6 contratos DB + e2e).
- **Evidência**: `.specify/validations/151-dm-unread/evidence.md`, `test-roadmap.md` e `captures/18-dm-unread-badge.png`.

## Gates executados

| Gate | Resultado |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 errors |
| `cargo test --workspace` | 148 passed / 119 ignored |
| `contract::dms::db_` | 17/17 passed (32.9s) |
| Full DB suite (`--ignored`) | 118/118 passed (337.5s) |
| `check_gate_integrity.py` | PASS, 12 legs / 118 contratos |
| `check_deploy_workflows.py` | PASS |
| `bun run check` | 4920 arquivos, 0 erros / 0 warnings |
| `bun run lint` | Prettier + ESLint limpos |
| `bun run test:unit -- --run --project server` | 26 arquivos / 117 testes |
| `bun run build` | SSR + client ok |
| Playwright alvo | 2 passed (9.8m); `/dms (unread badge)` sem achados axe |

## Cobertura por requisito

| Requisito | Como foi verificado |
|---|---|
| FR-001 — migration/backfill | Migration aditiva aplicada no boot dos contratos; linhas existentes recebem `NOW()`, conversas novas nascem `NULL`; `NULL` exercitado por `db_dm_unread_null_last_read_counts_all_peer_messages` |
| FR-002 — contagem por par | `db_dm_unread_counts_peer_messages_only` (próprias não contam), `db_dm_unread_after_read_counts_only_new_peer_messages`; e2e selo `1` |
| FR-002 — semântica de `NULL` | Conversa vazia = `0`; com mensagens do par e `last_read_at` `NULL` = todas; contrato dedicado |
| FR-003 — leitura só do ator + idempotência | `db_dm_read_marks_actor_only_and_is_idempotent`: `204`, contagem do ator zera, par inalterado, repetição `204` |
| FR-004 — ordem `404`/`403` | `find_in_org_in_tx` antes da checagem de participação; `db_dm_read_not_found_cross_org_or_unknown` (`404`) e `db_dm_read_forbidden_for_non_participant` (`403`), ambos sem mutação |
| FR-005 — selo e clique | E2E 7d: reload mostra selo `1`, clique na conversa já selecionada chama `POST /read` (`204`), selo some e permanece ausente após reload; `refresh` não marca (asserção de persistência após reload sem clique) |
| FR-005 — falha não fatal | `markConversationRead` é best-effort e `didLoadMessages` retorna sucesso antes da marcação; `check`/`lint`/`build` limpos |
| FR-006 — contratos/piso/e2e | 6 contratos novos, piso `dms 11 -> 17`, total `112 -> 118`; gate PASS 12/118; e2e 7d |
| Sem realtime | Nenhum WebSocket/evento de leitura adicionado; contagem vem de `GET /dms` e a UI zera localmente só após `204` |

## Riscos residuais

- Sem realtime: a contagem só atualiza no próximo `GET /dms`; não há push, badge no menu nem recibo visível ao par.
- A migration faz backfill com `NOW()`; mensagens anteriores à migration não aparecem como não lidas (intencional).
- `POST /read` não é idempotente por desenho de dados além do instante de leitura: repetições atualizam `last_read_at` para o novo `clock_timestamp()`, o que não altera a contagem na prática.
- A contagem é calculada na listagem com o índice existente; adequada ao volume 1:1 atual, sem contador denormalizado.
- **ACR (independente)**: `ACR151` revisou o commit `3390ad47df` em contexto limpo; veredito **correct**, sem blockers. Dois riscos residuais não bloqueantes: watermark `created_at` × `clock_timestamp()` em corrida de commit e `aria-label` em span sem role (axe/Chromium aceitam; P3 de acessibilidade). O segundo permanece como dívida visual/acessível registrada, sem bloquear a fatia.
- **[NV]**: CI remoto, promoção e deploy.

## Rollback

- **Código**: revert do merge em `dev`; rotas, DTO, cliente e UI voltam ao estado anterior, e o código antigo ignora as colunas novas.
- **Schema**: migration aditiva; reverter exige `DROP COLUMN participant_a_last_read_at, participant_b_last_read_at` em janela própria, preservando `dm_conversations`/`dm_messages`. O revert de código não depende do rollback de schema imediato.
