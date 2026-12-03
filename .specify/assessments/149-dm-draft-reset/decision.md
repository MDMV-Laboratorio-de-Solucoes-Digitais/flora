# Decision - 149: Limpar rascunho ao trocar de conversa em DMs

- **Slug**: `149-dm-draft-reset` · **Criado**: 2026-12-03
- **Veredito: go** · **Classificação**: `CORRECAO`
- **Artefatos revisados**: intake.md · research.md · problem.md · concept.md.
- **Handoff**: `/speckit.specify` (este ciclo).

## Scorecard

| Critério | Rating | Justificativa |
|---|---|---|
| Problem validity | strong | `draft` é único (linha 26) e os três caminhos de troca (97-150) não o reiniciam; o texto de A fica enviável em B. |
| Evidence strength | strong | Funções e linhas verificadas em `dms/+page.svelte`; nenhum consumidor de API lê o rascunho, então o defeito é 100% local. |
| Value vs. inaction | strong | Elimina risco de envio ao par errado e vazamento de conteúdo em módulo P0; inação mantém defeito de confiança sem cobertura. |
| Feasibility / appetite | strong | `small`: helper e três chamadas em um arquivo Svelte + um passo no smoke; sem backend/migration/dependência. |
| Strategic fit | strong | Correção de UX/segurança de dados em DMs, alinhada ao padrão Svelte 5 e à cobertura e2e já existente do módulo. |
| Risk posture | strong | Mudança pequena e reversível; risco residual restrito a limpar na hora errada, mitigado por comparação de id e preservação em falha de envio. |

## Escore do Bloco 5

`impacto 3 × confiança 5 × fechamento 3 × esforço⁻¹ 5 × risco⁻¹ 5 = 1125/3125` (denominador `3125`).
`fechamento = 3`: corrige o defeito e adiciona reprodução e2e, mas não fecha capítulo do ROADMAP nem introduz rascunhos por conversa.

## If go — Handoff

- **Abordagem escolhida**: opção 1 do concept — limpar `draft` somente quando a conversa efetivamente muda, em `selectConversation`, `openConversation` e na auto-seleção de `refresh`, preservando o rascunho na mesma conversa e em falha de envio.
- **In scope**: `apps/frontend/src/routes/(app)/dms/+page.svelte` (reset condicional) e `apps/frontend/tests/e2e/seed-flow.e2e.ts` (reprodução digitar em A → trocar para B → vazio; limpeza determinística de DMs), mais evidência/validação/release.
- **Out of scope**: rascunhos por conversa, persistência de rascunho, aviso/undo de descarte, backend, API REST, migrations, realtime e redesign do composer.
