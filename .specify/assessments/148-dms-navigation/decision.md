# Decision - 148: Mensagens diretas na navegação autenticada

- **Slug**: `148-dms-navigation` · **Criado**: 2026-12-03
- **Veredito: go** · **Classificação**: `IMPLEMENTACAO`
- **Artefatos revisados**: intake.md · research.md · problem.md · concept.md.
- **Handoff**: `/speckit.specify` (este ciclo).

## Scorecard

| Critério | Rating | Justificativa |
|---|---|---|
| Problem validity | strong | `/dms` existe e funciona, mas está ausente de `(app)/+layout.svelte:154-196`; a chave `nav.directMessages` já existe sem uso. |
| Evidence strength | strong | Rota, tela, guards, i18n e smoke verificados em código; inserção delimitada entre Arquivos e Notificações. |
| Value vs. inaction | moderate | Fecha a descoberta de um módulo P0 do ciclo 146 e alinha o shell; inação mantém a rota acessível apenas por URL. |
| Feasibility / appetite | strong | `small`: um arquivo de UI, um de teste, sem backend, migration ou dependência nova. |
| Strategic fit | strong | Constituição §IV (a11y/WCAG 2.2 AA) e padrão de navegação do shell; consumidor é o membro autenticado. |
| Risk posture | strong | Mudança aditiva de markup; rollback = revert; guardas e itens existentes intocados. |

## Escore do Bloco 5

`impacto 3 × confiança 5 × fechamento 3 × esforço⁻¹ 5 × risco⁻¹ 5 = 1125/3125` (denominador `3125`).
`fechamento = 3`: torna o módulo descobrível e coberto por smoke, mas não fecha capítulo do ROADMAP nem adiciona não lidos/realtime.

## If go — Handoff

- **Abordagem escolhida**: opção 1 do concept — item de sidebar com ícone `MessageCircle`, rótulo `nav.directMessages`, href `/dms`, após Arquivos e antes de Notificações.
- **In scope**: `apps/frontend/src/routes/(app)/+layout.svelte` (import do ícone + botão) e `apps/frontend/tests/e2e/seed-flow.e2e.ts` (assertions de link/URL/heading e axe em `/dms`), mais evidência/validação/release.
- **Out of scope**: backend, API REST, migrations, realtime/WebSocket, não lidos, edição/exclusão, anexos, command palette, redesign do shell.
