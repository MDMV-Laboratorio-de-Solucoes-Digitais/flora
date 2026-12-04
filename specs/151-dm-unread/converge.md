# Converge — 151: Contagem de não lidos em DMs

- **Data**: 2026-12-04 · **Modo**: append-only (pós-implementação).

## Entregue vs. especificado

| Requisito | Entrega | Evidência |
|---|---|---|
| FR-001 | Migration aditiva `flora-core/src/migrations/sql/20261204000001_dm_read_state.sql` com `participant_a_last_read_at`/`participant_b_last_read_at` (`TIMESTAMPTZ` nulos) e backfill `NOW()` das linhas existentes; `FromRow` de `DmConversation` atualizado sem serializar os campos | migration; `db_dm_unread_null_last_read_counts_all_peer_messages`; gate DB |
| FR-002 | `DmConversationSummary.unread_count`; subconsulta em `list_for_user_in_tx` filtra `sender_id = par`, org da conversa e `created_at > last_read_at` do ator, com `NULL` contando todas; conversa vazia = `0` | `db_dm_unread_counts_peer_messages_only`, `..._null_last_read...`, `..._after_read...`; e2e 7d |
| FR-003 | `POST /api/v1/dms/{conversation_id}/read` responde `204` via `finish_tenant_tx`; `mark_read_in_tx` atualiza só a coluna do ator com `clock_timestamp()`; repetição permanece `204` | `db_dm_read_marks_actor_only_and_is_idempotent`; e2e 7d (`204`) |
| FR-004 | `find_in_org_in_tx` por `(organization_id, id)` retorna `404` para ausente/cross-org antes da checagem de participação, que retorna `403`; rejeições não escrevem | `db_dm_read_not_found_cross_org_or_unknown`, `db_dm_read_forbidden_for_non_participant` |
| FR-005 | `unreadCount`/`markDmRead` no cliente; selo com `aria-label` (`dms.unreadCount`); `didLoadMessages` não marca; `selectConversation` (inclusive mesmo id) e `openConversation` marcam após carregar e zeram só no sucesso; `refresh` não marca; falha é não fatal | `dms.ts`, `(app)/dms/+page.svelte`, `pt-BR.ts`; e2e 7d; axe sem achados; `check`/`lint`/`build` |
| FR-006 | 6 contratos DB novos; piso `dms 11 -> 17` em `rust.yml`, `FLOORS` e `AGENTS.md` (total `112 -> 118`); e2e 7d com fixture SQL do Bob, selo `1`, clique e persistência após reload; sem realtime/dependência nova | contratos 17/17; gate PASS 12 legs / 118; e2e 2 passed |

## Desvios e decisões

- **Desvios**: nenhum. A entrega seguiu o plan em arquivos, nomes, semântica e pisos.
- A mensagem `404` reutiliza `Error::MessageNotFound` (não há variante própria de conversa), conforme apontado no `analyze.md`; não altera o contrato observável.
- `test.setTimeout` do alvo Playwright foi elevado para 420s; o smoke rápido excede 100 req/60s, então há espera de 61s antes do reload final. Nenhuma asserção foi removida.
- Sem realtime, sem recibo ao par, sem badge no menu, sem dependência nova — dívida consciente registrada como advisory não bloqueante.

## Pendências

- **T007** concluído: ACR independente `correct`, sem blockers; dívida P3 (aria-label em span sem role) registrada.
- CI remoto no head do PR, promoção `dev -> main` e deploy são `[NV]` nesta validação local.
