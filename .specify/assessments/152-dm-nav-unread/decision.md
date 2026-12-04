# Decision - 152: Total de não lidos na navegação

- **Slug**: `152-dm-nav-unread` · **Criado**: 2026-12-04
- **Veredito: go** · **Classificação**: `IMPLEMENTACAO` (sem migration)
- **Artefatos revisados**: intake.md · research.md · problem.md · concept.md.
- **Handoff**: `/speckit.specify` (este ciclo).

## Scorecard

| Critério | Rating | Justificativa |
|---|---|---|
| Problem validity | strong | O estado de leitura existe desde 151, mas o total não é visível fora de `/dms`; a lacuna é observável e o consumidor é nomeado. |
| Evidence strength | strong | Router, repositório, modelo, DTO, store patterns, layout, página, i18n, e2e e pisos foram lidos por linha; a query reutiliza colunas verificadas. |
| Value vs. inaction | strong | Fecha a descoberta de DMs novas na navegação e alinha DMs ao contador de notificações; sem isso, a entrega de 151 fica restrita a uma rota. |
| Feasibility / appetite | strong | Uma query agregada, uma rota GET, um store, ajustes de layout/página e 2 contratos; sem migration, dependência ou realtime. |
| Strategic fit | strong | Completa o ciclo de DMs 1:1 sobre 146/150/151 e reutiliza o schema existente. |
| Risk posture | low | Somente leitura, sem schema; os riscos são tipo de `SUM`, corrida de store e acessibilidade do selo recolhido, todos com mitigação local. |

## Escore do Bloco 5

`impacto 3 × confiança 5 × fechamento 3 × esforço⁻¹ 4 × risco⁻¹ 5 = 900/3125` (denominador `3125`).

- `impacto = 3`: melhora descoberta e retenção de mensagens, mas não é funcionalidade de crescimento nem fecha capítulo do ROADMAP.
- `confiança = 5`: todos os pontos de integração e o schema de 151 foram verificados; não há decisão técnica aberta.
- `fechamento = 3`: entrega contrato, agregação, store, selo, sincronização e e2e; não inclui realtime nem push.
- `esforço⁻¹ = 4`: uma query, uma rota, um store e 2 contratos; sem migration.
- `risco⁻¹ = 5`: operação somente leitura sobre schema estável; falha é não fatal na UI.

## If go — Handoff

- **Abordagem escolhida**: opção 1 do concept — `GET /api/v1/dms/unread-count` com agregação no repositório, `DmUnreadStore` compartilhado, selo no item de DMs do layout e sincronização pela página `/dms`.
- **In scope**: `flora-core/src/repositories/dm_repository.rs`, `flora-api/src/routes/dms.rs`, `flora-tests/src/contract/dms.rs`, `.github/workflows/rust.yml`, `scripts/ci/check_gate_integrity.py`, `AGENTS.md`, `README.md`, `apps/frontend/src/lib/api/dms.ts`, `apps/frontend/src/lib/state/DmUnreadStore.svelte.ts`, `apps/frontend/src/lib/i18n/pt-BR.ts`, `apps/frontend/src/routes/(app)/+layout.svelte`, `apps/frontend/src/routes/(app)/dms/+page.svelte` e `apps/frontend/tests/e2e/seed-flow.e2e.ts`.
- **Out of scope**: realtime/WebSocket, polling, push/e-mail, badge por conversa (já em 151), recibo visível ao par, anexos, DMs em grupo, mute, arquivamento, mudanças de RBAC, redesign e qualquer migration.
- **Condicionantes**: a rota estática `/unread-count` é registrada antes das rotas `/{conversation_id}/...`; a query soma apenas mensagens do par após o `last_read_at` do ator e faz cast de `SUM` para `bigint`; o store invalida respostas antigas quando a página sincroniza; o layout busca ao montar/trocar contexto e trata falha como `warn`; o e2e prova o selo fora de `/dms` com reload em `/tasks` e usa correspondência exata para não colidir com o `aria-label` do botão recolhido. Qualquer atualização ao vivo exigirá fatia própria.

Veredito: go
