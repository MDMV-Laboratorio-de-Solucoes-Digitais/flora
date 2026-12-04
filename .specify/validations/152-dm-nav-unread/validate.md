# Validate - 152: Total de não lidos na navegação

- **Data**: 2026-12-04 · **Veredito**: go local (e2e `[NV]`; ACR independente pendente)
- **Status**: PASS local para API, store, pisos e gates de frontend; Playwright final não executado localmente; CI remoto `[EV]` no head `b66a2968` (`e2e-browser` 9m03/8m39). ACR independente `ACR152` **correct**, sem blockers.
- **Escopo**: FR-001..FR-008 (endpoint agregado, query no repositório, rota estática/DTO, store compartilhada, selo acessível aberto/recolhido, sincronização em `/dms`, i18n, 2 contratos DB + pisos 19/120 + e2e).
- **Evidência**: `.specify/validations/152-dm-nav-unread/evidence.md` e `test-roadmap.md`; captura planejada `18b-dm-nav-unread-total.png` (produzida pelo e2e).

## Gates executados

| Gate | Resultado |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 errors |
| `cargo test --workspace` | 148 passed / 121 ignored |
| `contract::dms::db_` | 19/19 passed (37.9s) |
| Full DB suite (`--ignored`) | 120/120 passed (607s) |
| `check_gate_integrity.py` | PASS, 12 legs / 120 contratos |
| `check_deploy_workflows.py` | PASS |
| `bun run check` | 4921 arquivos, 0 erros / 0 warnings |
| `bun run lint` | Prettier + ESLint limpos |
| `bun run test:unit -- --run --project server` | 26 arquivos / 117 testes |
| `bun run build` | SSR + client ok |
| Playwright alvo | não executado localmente; CI remoto `[NV]` |

## Cobertura por requisito

| Requisito | Como foi verificado |
|---|---|
| FR-001 — endpoint autenticado e escopado | Contratos chamam `GET /unread-count` com token e `require_org`; `db_dm_total_unread_counts_peer_messages_only` prova soma do par; `..._after_read_is_zero` prova `204` → `0` |
| FR-002 — agregação única, sem schema | `total_unread_for_user_in_tx` com uma query, `COALESCE(..., 0)::bigint`; diff sem migration/índice/coluna; contratos 19/19 |
| FR-003 — rota estática e DTO mínimo | `/unread-count` registrada antes de `/{conversation_id}`; `DmUnreadCountResponse` só serializa `unread_count`; contratos exercitam a rota |
| FR-004 — store e concorrência | `DmUnreadStore.svelte.ts` com `sequence` invalidando respostas antigas e `refresh` não fatal; `check`/`lint`/`build` limpos |
| FR-005 — selo acessível | Layout busca no `$effect` de contexto (mount/troca de sessão), limpa ao perder contexto, registra `warn` em falha; selo `role="status"` com `aria-label` e `aria-label` recolhido incluindo o total; compilação e build limpos |
| FR-006 — sincronização em `/dms` | `setFromConversations` após `refresh`, `markConversationRead` e `openConversation`; `sendMessage` sem efeito (inspeção); e2e cobre o clique → ausência do selo `[NV]` |
| FR-007 — i18n | `dms.unreadCountTotal` presente em `pt-BR.ts`; `check`/build limpos |
| FR-008 — contratos/pisos/e2e | 2 contratos novos, piso `dms 17 -> 19`, total `118 -> 120`; gate PASS 12/120; `AGENTS.md`/`README.md` acompanham; e2e `[NV]` |
| Sem realtime/migration/dependência | Diff restrito aos 13 arquivos do plano; nenhum WebSocket, polling, migration ou dependência nova |

## Riscos residuais

- **E2E validado no CI**: a prova de UI (selo fora de `/dms`, leitura e persistência) fica com o CI remoto no head do PR (`[NV]`). O alvo usa timeout de 420s e três esperas de 61s no smoke (bucket 100 req/60s); a execução é mais lenta que o smoke padrão.
- **Sem realtime/polling**: o total só é atualizado ao carregar o layout (mount/troca de sessão) e pelas ações em `/dms`; uma mensagem recebida com a aplicação aberta não atualiza o selo até a próxima navegação/entrada em `/dms`. Dívida consciente, não bloqueante.
- **Query repetida**: o predicado do total repete a subconsulta de `list_for_user_in_tx`; duas ocorrências não justificam extração agora (`analyze.md`, achado 2). Sem impacto no contrato.
- **Selo recolhido**: coberto por padrão existente e correspondência exata no e2e; a execução final do axe permanece `[NV]`.
- **ACR (independente)**: `ACR152` revisou `da2f303224`: correct, sem blockers; P3 de log superseded corrigido.

## Rollback

- **Código**: revert do merge em `dev`; a rota, o DTO, o store, o selo e as chamadas de sincronização voltam ao estado anterior.
- **Schema**: nenhum — a entrega não cria migration, coluna, tabela, índice ou política; nada a reverter no banco.
