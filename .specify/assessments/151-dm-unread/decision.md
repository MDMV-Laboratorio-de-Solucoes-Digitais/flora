# Decision - 151: Contagem de não lidos em DMs

- **Slug**: `151-dm-unread` · **Criado**: 2026-12-03
- **Veredito: go** · **Classificação**: `IMPLEMENTACAO`
- **Artefatos revisados**: intake.md · research.md · problem.md · concept.md.
- **Handoff**: `/speckit.specify` (este ciclo).

## Scorecard

| Critério | Rating | Justificativa |
|---|---|---|
| Problem validity | strong | A lista de DMs não distingue mensagens novas do par e não há ação de leitura; o contrato e a evidência de código estão verificados. |
| Evidence strength | strong | Schema, repositório, DTO, router, cliente, página, contratos, pisos e e2e inspecionados por linha; a migration é a próxima na ordem. |
| Value vs. inaction | strong | Torna visível o que chega no canal mais privado e dá ao usuário controle para zerar o estado; sem isso, mensagens passam despercebidas. |
| Feasibility / appetite | medium | Migration aditiva, subconsulta, um handler, 6 contratos e UI; sem dependência nova, mas com cuidado de backfill e ordem `404`/`403`. |
| Strategic fit | strong | Completa o ciclo de vida das DMs 1:1 sobre 146/150 e alinha DMs ao que notificações já oferecem. |
| Risk posture | moderate | Backfill e semântica de `NULL` são sensíveis; mitigados por migration explícita, `clock_timestamp()` e contratos de contagem/leitura. |

## Escore do Bloco 5

`impacto 3 × confiança 4 × fechamento 3 × esforço⁻¹ 3 × risco⁻¹ 3 = 324/3125` (denominador `3125`).

- `impacto = 3`: melhora percepção e retenção de mensagens, mas não é uma funcionalidade de crescimento nem fecha um capítulo do ROADMAP.
- `confiança = 4`: todos os pontos de integração foram verificados e não há decisão técnica aberta.
- `fechamento = 3`: entrega contagem, leitura, autorização, UI e e2e; não inclui realtime, recibo ao par ou badge no menu.
- `esforço⁻¹ = 3`: migration + backend + 6 contratos + cliente/UI + e2e, sem dependência nova.
- `risco⁻¹ = 3`: migration e semântica de leitura exigem cuidado, mitigadas por backfill, `clock_timestamp()` e testes determinísticos.

## If go — Handoff

- **Abordagem escolhida**: opção 1 do concept — colunas nulas de última leitura por participante, `unread_count` calculado na listagem e `POST /api/v1/dms/{conversation_id}/read` (`204`) com ordem `404` de conversa/org → `403` de participação.
- **In scope**: `flora-core/src/migrations/sql/20261204000001_dm_read_state.sql`, `flora-core/src/models/dm.rs`, `flora-core/src/repositories/dm_repository.rs`, `flora-api/src/routes/dms.rs`, `flora-tests/src/contract/dms.rs`, `.github/workflows/rust.yml`, `scripts/ci/check_gate_integrity.py`, `AGENTS.md`, `apps/frontend/src/lib/api/dms.ts`, `apps/frontend/src/lib/i18n/pt-BR.ts`, `apps/frontend/src/routes/(app)/dms/+page.svelte` e `apps/frontend/tests/e2e/seed-flow.e2e.ts`.
- **Out of scope**: realtime/WebSocket, recibo de leitura visível ao par, badge no menu, push/e-mail, mute, arquivamento, DMs em grupo, anexos, mudanças de RBAC e redesign da tela.
- **Condicionantes**: a migration faz backfill das linhas existentes com `NOW()`; conversas novas ficam com `NULL` (todas as mensagens do par não lidas). A marcação usa `clock_timestamp()`. `refresh` não marca leitura; só o clique explícito em uma conversa (`selectConversation`, inclusive no mesmo id) e `openConversation`. Qualquer recibo por mensagem ou atualização em tempo real exigirá fatia própria.

Veredito: go
