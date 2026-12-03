# Decision - 150: Editar e excluir DMs do próprio autor

- **Slug**: `150-dm-edit-delete` · **Criado**: 2026-12-03
- **Veredito: go** · **Classificação**: `IMPLEMENTACAO`
- **Artefatos revisados**: intake.md · research.md · problem.md · concept.md.
- **Handoff**: `/speckit.specify` (este ciclo).

## Scorecard

| Critério | Rating | Justificativa |
|---|---|---|
| Problem validity | strong | DMs são imutáveis na API e na UI; o schema já suporta mutação, mas não há rota, repositório, contrato ou ação. |
| Evidence strength | strong | Router, handler, repositório, schema, cliente, página, contratos e pisos verificados por linha; o padrão de canais serve de referência próxima. |
| Value vs. inaction | strong | Fecha a lacuna de correção/remoção no canal mais privado, reduz exposição de conteúdo e elimina intervenção manual para remover uma DM. |
| Feasibility / appetite | medium | Dois handlers, três métodos de repositório, cinco contratos, UI e e2e; sem migration ou dependência, mas com lockstep de gate e cuidado de `403`/`404`. |
| Strategic fit | strong | Completa o ciclo de vida das DMs 1:1 sobre a base do 146 e alinha DMs ao que o chat de canais já oferece. |
| Risk posture | moderate | Exclusão física é irreversível e a ordem de checagem é sensível; mitigada por confirmação na UI, escopo por org/conversa e contratos de 403/404/422. |

## Escore do Bloco 5

`impacto 4 × confiança 4 × fechamento 4 × esforço⁻¹ 2 × risco⁻¹ 3 = 384/3125` (denominador `3125`).

- `impacto = 4`: corrige um risco real de conteúdo permanente em DMs, embora não seja uma nova funcionalidade de crescimento.
- `confiança = 4`: todos os pontos de integração e padrões estão no repositório e foram verificados.
- `fechamento = 4`: entrega edição, exclusão, autorização, UI, selo e cobertura de contrato/e2e; não fecha um capítulo inteiro do ROADMAP.
- `esforço⁻¹ = 2`: backend + frontend + cinco contratos + e2e, sem migration.
- `risco⁻¹ = 3`: mutação destrutiva e distinção `403`/`404`, mitigadas por desenho e testes.

## If go — Handoff

- **Abordagem escolhida**: opção 1 do concept — `PATCH`/`DELETE` em `/api/v1/dms/{conversation_id}/messages/{message_id}`, com participação (`403`), mensagem no escopo da conversa/org (`404`), autor (`403`), validação 1..10000/`trim` (`422`), atualização de `content`/`updated_at` e exclusão física (`204`).
- **In scope**: `flora-core/src/repositories/dm_repository.rs` (métodos de leitura/atualização/exclusão escopados), `flora-api/src/routes/dms.rs` (DTO, router e handlers), `flora-tests/src/contract/dms.rs` (5 contratos), `.github/workflows/rust.yml` + `scripts/ci/check_gate_integrity.py` (piso `dms 11`, total `112`), `AGENTS.md` (lockstep dos pisos), `apps/frontend/src/lib/api/dms.ts`, `apps/frontend/src/routes/(app)/dms/+page.svelte` e `apps/frontend/tests/e2e/seed-flow.e2e.ts`.
- **Out of scope**: realtime/WebSocket, não lidos, anexos, DMs em grupo, migration/soft delete/tombstone, histórico de edições, janela de edição, moderação administrativa, exclusão "para mim" e alterações de RBAC.
- **Condicionantes**: nenhum bloqueio; a exclusão física é decisão explícita desta fatia e qualquer auditoria/restauração futura exigirá migration própria.
