# Decision — 143: Respostas de thread visíveis após exclusão do pai

- **Slug**: `143-orphan-replies`
- **Decided**: 2026-12-02
- **Verdict**: go
- **Classificação**: `CORREÇÃO`

## Scorecard

| Critério | Rating | Justificativa |
|---|---|---|
| Problem validity | strong | P2 do `ACRPromo141`: respostas persistem no banco/API mas ficam invisíveis quando o pai é excluído (UI ou WS). |
| Evidence strength | strong | `ChatLayout.svelte` itera raízes e aninha respostas; `delete_message` só faz soft-delete do alvo; o ACR de promoção do 141 registrou o caso. |
| Value vs. inaction | strong | Evita perda silenciosa de histórico no chat; consumidor = membros do canal. |
| Feasibility / appetite | strong | `small`: helper + seção + testes; sem backend, migration ou contrato. |
| Strategic fit | moderate | `OBJETIVO.md` P0 (mensagens persistidas/realtime confiável); acessibilidade (§IV). |
| Risk posture | strong | Somente renderização; dados intocados; rollback = revert. |

## Escore do Bloco 5

`impacto 3 × confiança 5 × fechamento 3 × esforço⁻¹ 5 × risco⁻¹ 5 = 1125/3125` (denominador `3125`).
`fechamento = 3`: fecha `BF-CHAT-03` (P2 do ACR 141) e o drift documental do 141; não fecha capítulo do ROADMAP.

## If go

- **In scope**: `apps/frontend/src/lib/utils/threadMessages.ts` (novo), `ChatLayout.svelte`, `i18n/pt-BR.ts`, `tests/unit/thread-messages.test.ts` (novo), correções de `.specify/validations/141-chat-ownership/evidence.md` e `specs/141-chat-ownership/{converge,plan}.md`, artefatos 143.
- **Out of scope**: exclusão em cascata no backend, bloqueio 409 para pai com respostas, controles de edição/exclusão nas respostas, mudanças de contrato.
