# Release - 152: Total de não lidos na navegação

- **Versão**: `0.28.0 -> 0.29.0` (MINOR)
- **Tipo**: funcionalidade (FR-001..FR-008)
- **Status**: proposto (tag e bump de manifestos ficam com o SWE)
- **Changelog**:
  - feat(dms): novo `GET /api/v1/dms/unread-count` retorna `{ unread_count }` com o total de mensagens do par não lidas pelo ator em todas as conversas da organização, usando uma única query agregada e o estado de leitura de 151 (sem migration).
  - feat(dms): store compartilhada `DmUnreadStore` mantém o total coerente entre layout e `/dms`, invalidando respostas antigas e tratando falha como não fatal.
  - feat(dms): selo acessível no item "Mensagens diretas" da navegação, visível com a sidebar aberta ou recolhida, com `dms.unreadCountTotal`, zerado ao abrir/marcar leitura e persistente após reload.
  - test(dms): 2 contratos DB cobrem soma entre conversas/exclusão das próprias/`0` vazio e total `0` após `POST /read` (idempotente, só o ator); piso `dms 17 -> 19`, total `118 -> 120`; e2e estende o passo `7d` com selo fora de `/dms`, leitura e persistência.
- **Evidência**: `.specify/validations/152-dm-nav-unread/evidence.md`; `validate.md`.
- **Rollback**:
  - Código: revert do merge em `dev`; rota, DTO, store, selo e sincronizações voltam ao estado anterior.
  - Schema: nenhum — sem migration, coluna, tabela, índice ou política; nada a reverter no banco.

## Mapeamento FR → tarefas

| FR | Entrega | Tarefa |
|---|---|---|
| FR-001 | `GET /api/v1/dms/unread-count` autenticado e escopado, `{ unread_count }` com soma do par pós-leitura | T001, T002 |
| FR-002 | `total_unread_for_user_in_tx` com query agregada única e `::bigint`, sem schema novo | T001 |
| FR-003 | Rota estática antes das dinâmicas, `DmUnreadCountResponse` mínimo, `begin_tenant`/`finish_tenant_tx` | T002 |
| FR-004 | `DmUnreadStore.svelte.ts` com `count`, `refresh`, `setFromConversations`, sequência e falha não fatal | T004, T005 |
| FR-005 | Selo acessível aberto/recolhido, fetch no `$effect` de contexto, `warn` em falha | T004 |
| FR-006 | Sincronização em `/dms` após `refresh`/read/open; `sendMessage` sem efeito | T005 |
| FR-007 | `dms.unreadCountTotal` em `pt-BR.ts` | T004 |
| FR-008 | 2 contratos DB, piso `dms 19`/total 120, e2e `7d`, sem realtime/polling | T003, T005, T006 |

## Pendências

- ACR independente (`ACR152`) em andamento; CI remoto no head do PR, promoção `dev -> main` e deploy são `[NV]` nesta validação local.
