# Release — 140: Endurecimento do quadro de tarefas

**Data**: 2026-12-01 · **Status**: proposto (tag e bump de manifests ficam com o SWE)

## SemVer

`0.25.0 → 0.25.1` — PATCH documental na linha de releases (manifests permanecem em `0.1.0` até o SWE decidir o bump/tag). Corrige comportamento observável sem alterar o contrato HTTP: `assignee_name` passa a ser `null` para atribuições fora da organização, `<select>` reverte em falha de `PATCH`, rótulos não exibem UUID e o foco do fluxo de exclusão é restaurado. Sem migrations SQL e sem dependências novas.

## Changelog

- `T001` (`#485`): `PgUserRepository::find_member_names_in_tx` (join `memberships` por `organization_id`); `enrich_tasks_in_tx`/`enrich_task_in_tx` escopados pela organização da sessão; contrato PG18 `db_task_list_hides_cross_org_assignee_name` e lockstep `tasks 8 -> 9` (`95` total) em `rust.yml`, `check_gate_integrity.py` e `AGENTS.md`.
- `T002` (`#486`): `resolveAssigneeLabel` com `unknownLabel` (nunca UUID) e `resolveSelectOutcome`; `KanbanBoard.svelte` restaura o `<select>` quando o `PATCH` falha, devolve foco no fluxo de exclusão e expõe `aria-busy`; `/tasks` com callbacks `Promise<void>`, banners `role="alert"`/`role="status"` e fallback de usuário atual sem UUID; chaves `tasks.unknownAssignee`/`tasks.you`.
- `T003` (`#487`): testes Vitest dos helpers, E2E com auditoria WCAG 2.2 AA e artefatos R4/R7 (`test-roadmap.md`, `evidence.md`, `validate.md`, este release).

## Evidência de aceite

Ver `.specify/validations/140-task-board-hardening/evidence.md` e `validate.md`.

## Rollback

Reverter o merge do PR em `dev` (ou o commit correspondente) e redeployar; sem migrations, sem dados alterados e sem dependências novas. Nenhum item `[NV]` depende de configuração operacional.
