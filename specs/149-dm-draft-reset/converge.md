# Converge — 149: Rascunho de DM não vaza entre conversas

- **Data**: 2026-12-03 · **Modo**: append-only (pós-implementação).

## Entregue vs. especificado

| Requisito | Entrega | Evidência |
|---|---|---|
| FR-001 | `selectConversation` limpa `draft` ao trocar de id via helper `setSelectedConversation` | diff em `dms/+page.svelte`; passo 7b |
| FR-002 | `openConversation` limpa `draft` ao abrir outra conversa via o mesmo helper | passo 7b (Bob → Carol) |
| FR-003 | `refresh` usa o helper no auto-select; troca de seleção limpa o rascunho | inspeção + helper compartilhado |
| FR-004 | No-op da mesma conversa e envio falho preservam `draft`; o helper só limpa quando `nextId !== selectedConversationId` | diff; envio inalterado |
| FR-005 | E2E digita em Bob, abre Carol e verifica `''`; digita em Carol, clica em Bob na lista e verifica `''`; digita de novo em Bob, reclica em Bob e verifica o rascunho preservado; axe no estado selecionado | `seed-flow.e2e.ts` 7b; evidence |

## Desvios e decisões

- `refresh` não tem gatilho de UI; a regra é coberta por inspeção e pelo helper usado também nos dois caminhos testados.
- O teste limpa `dm_messages`/`dm_conversations` da org Acme no início para manter o estado vazio determinístico.
- `16-dms-draft-reset.png` é a captura do composer vazio logo após abrir Carol (passo 7b), antes do clique que volta a Bob.
- O passo 7b agora também assere o caminho de clique na lista (Carol → Bob limpa o rascunho) e a preservação na mesma conversa (clique repetido em Bob mantém `rascunho bob`); o axe do estado selecionado ocorre após esse último clique.
- Nenhum backend, migration, contrato ou i18n foi alterado.

## Pendências

- T005 (ACR independente) a executar.
- CI remoto, ACR pós-push e promoção são `[NV]`.
