# Converge — 152: Total de não lidos na navegação

- **Data**: 2026-12-04 · **Modo**: append-only (pós-implementação).

## Entregue vs. especificado

| Requisito | Entrega | Evidência |
|---|---|---|
| FR-001 | `GET /api/v1/dms/unread-count` exige sessão e organização e responde `200` com `{ unread_count }`, somando em todas as conversas do ator as mensagens do par posteriores ao `last_read_at` (`NULL` conta todas); ator sem pendências recebe `0` | `flora-api/src/routes/dms.rs`; `db_dm_total_unread_counts_peer_messages_only`, `db_dm_total_unread_after_read_is_zero`; 19/19 |
| FR-002 | `total_unread_for_user_in_tx(executor, org_id, user_id) -> Result<i64>` com uma query agregada sobre `dm_conversations`/`dm_messages`, `COALESCE(..., 0)::bigint` e o mesmo predicado de par/leitura da listagem; sem migration, coluna, tabela ou índice | `flora-core/src/repositories/dm_repository.rs`; diff sem schema; contratos 19/19 |
| FR-003 | `/unread-count` registrada antes de `/{conversation_id}`; `DmUnreadCountResponse` com apenas `unread_count: i64`; handler usa `require_org`, `begin_tenant` e `finish_tenant_tx` | `dms.rs` (`create_dms_router`, `unread_count`); contratos; `cargo clippy` 0 |
| FR-004 | `DmUnreadStore.svelte.ts` com `count` (`$state`), `refresh` via `fetchDmUnreadCount` e `setFromConversations`; contador `sequence` invalida respostas antigas; `refresh`/`clear` não fatais; instância única exportada | store; `check` 4921/0/0; `lint`; `build` |
| FR-005 | Layout `(app)` busca no `$effect` de contexto (mount/troca de sessão), limpa ao perder contexto, registra `warn` em falha e renderiza selo `role="status"` com `aria-label` quando `count > 0`, aberto ou recolhido (o `aria-label` do botão recolhido inclui o total) | `(app)/+layout.svelte`; `check`/`build` |
| FR-006 | `/dms` chama `setFromConversations` após `refresh`, `markConversationRead` (sucesso) e `openConversation`; `sendMessage` inalterado | `dms/+page.svelte`; e2e `7d` `[NV]` |
| FR-007 | `dms.unreadCountTotal` = `'Não lidas no total: {count}'` adicionada sem alterar `dms.unreadCount` | `pt-BR.ts:150` |
| FR-008 | 2 contratos DB ignorados; `rust.yml` `dms 19`, `FLOORS["dms"] = 19`, total 120 em `AGENTS.md`/`README.md`; e2e cobre selo total `1` fora de `/dms`, ausência após leitura e persistência; sem realtime/polling/dependência nova | contratos 19/19 (37.9s); full DB 120/120 (607s); gate PASS 12/120; e2e `[NV]` |

## Desvios e decisões

- **Desvios**: nenhum. A entrega seguiu o plan em arquivos, nomes, semântica e pisos.
- O total repete o predicado da listagem em vez de extrair SQL compartilhado; duas ocorrências não justificam abstração agora (`analyze.md`, achado 2).
- O e2e reutiliza o passo `7d` e as três esperas de 61s (bucket 100 req/60s), incluindo antes do 7c e do reload em `/tasks`; `test.setTimeout` permanece em 420s. Nenhuma asserção foi removida.
- Sem migration, realtime, polling, recibo de leitura ao par, badge no menu ou dependência nova — dívida consciente registrada como advisory não bloqueante (dono: time de DMs; próximo passo: avaliar realtime quando houver canal de eventos de DM).

## Pendências

- **ACR independente (`ACR152`)**: `correct`, sem blockers; P3 de log superseded corrigido.
- CI remoto no head do PR, promoção `dev -> main` e deploy são `[NV]` nesta validação local; a execução final do Playwright também ficou `[NV]` localmente.
