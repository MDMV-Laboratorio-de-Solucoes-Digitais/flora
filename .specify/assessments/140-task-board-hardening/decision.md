# Decision — 140: Endurecimento do quadro de tarefas

- **Slug**: `140-task-board-hardening`
- **Decided**: 2026-12-01
- **Verdict**: go
- **Artifacts reviewed**: intake.md | research.md | problem.md | concept.md

## Scorecard

| Critério | Rating | Justificativa |
|---|---|---|
| Problem validity | strong | Quatro defeitos reproduzíveis em código e registrados pelo ACR do ciclo 139 (comentários `#483`/`#484`). |
| Evidence strength | strong | `tasks.rs` usa `find_by_ids_in_tx` sem `memberships`; `KanbanBoard.svelte` não aguarda o callback; `resolveAssigneeLabel` devolve UUID; foco não retorna. |
| Value vs. inaction | moderate | Fecha vazamento de metadado cross-org e duas classes de erro visível no módulo P0 de Tarefas. |
| Feasibility / appetite | strong | `small`: sem migration, sem dependência nova, sem mudança de contrato HTTP. |
| Strategic fit | strong | Constituição §IV (rigor/a11y) e §V (TDD); isolamento multi-tenant (ADR-0005). |
| Risk posture | strong | Mudança de leitura (nome) e de UI; `assignee_id`/status não mudam; rollback = revert. |

## Escore do Bloco 5

`impacto 3 × confiança 5 × fechamento 3 × esforço⁻¹ 4 × risco⁻¹ 5 = 900/3125` (denominador `3125`).
`fechamento = 3`: fecha 4 dos 7 itens não-bloqueantes do ACR 139; não fecha capítulo do ROADMAP.

## If go — Handoff to `/speckit.specify`

- **Chosen approach**: opção 3 (escopar o nome, preservar `assignee_id`) + restauração de select por sinal de sucesso (`Promise<void>` com exceção capturada pelo componente).
- **In scope**: `flora-core/src/repositories/user_repository.rs`, `flora-api/src/routes/tasks.rs`, `flora-tests/src/contract/tasks.rs`, `.github/workflows/rust.yml`, `scripts/ci/check_gate_integrity.py`, `AGENTS.md`, `apps/frontend/src/lib/components/tasks/{status-patch.svelte.ts,KanbanBoard.svelte}`, `apps/frontend/src/routes/(app)/tasks/+page.svelte`, `apps/frontend/src/lib/i18n/pt-BR.ts`, `apps/frontend/tests/unit/*`.
- **Out of scope**: migrations SQL, 403-vs-404 cross-org (decisão de produto do SWE), rate-limit por IP/proxy (decisão de topologia de deploy), tema escuro/E2E de falha forçada de PATCH.
