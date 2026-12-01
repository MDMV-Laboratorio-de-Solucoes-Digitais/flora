# Decision — 139: Quadro colaborativo de tarefas por workspace e controles acessíveis WCAG 2.2 AA

- **Slug**: `139-collaborative-workspace-tasks`
- **Decided**: 2026-12-01
- **Verdict**: go
- **Artifacts reviewed**: intake.md | research.md | problem.md | concept.md

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | strong | Bug reproduzível no código (`tasks.rs:189`) oculta tarefas sem responsável e de colegas; `KanbanBoard.svelte` carece de alternativa sem arraste (WCAG 2.2 SC 2.5.7). |
| Evidence strength | strong | Verificado diretamente em `tasks.rs`, `task_repository.rs`, `KanbanBoard.svelte`, `dev-seed.sql` e `seed-flow.e2e.ts`. |
| Value vs. inaction | strong | Restaura colaboração real de equipe no módulo P0 de Tarefas e elimina barreira de acessibilidade. |
| Feasibility / appetite | strong | Appetite `small`; endpoints `PATCH`/`DELETE` e `fetchOrganizationMembers` já existem, zero migrations SQL. |
| Strategic fit | strong | Alinhado a `OBJETIVO.md` §2 (P0 Execução), Constituição §IV (WCAG 2.2 AA) e `TenantTx` (ADR-0005). |
| Risk posture | strong | Isolamento multi-tenant preservado (`TenantTx`, `ensure_workspace_in_org_in_tx`, `ensure_user_in_org_in_tx`, `require_member_in_tx`); compatível com E2E existente. |

## If go — Handoff to `/speckit.specify`

- **Chosen approach**: Option B (`concept.md`).
- **In scope**: `task_repository.rs`, `tasks.rs`, `contract/tasks.rs`, `rust.yml`, `check_gate_integrity.py`, `AGENTS.md`, `pt-BR.ts`, `components/tasks/*`, `routes/(app)/tasks/+page.svelte`, `tests/unit/*`, `tests/e2e/seed-flow.e2e.ts`.
- **Out of scope**: migrations SQL, edição inline de título/descrição em modal separado, `TaskStore.svelte.ts` legado.
