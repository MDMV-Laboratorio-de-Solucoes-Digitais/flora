# Release — 139: Quadro colaborativo de tarefas por workspace

**Data**: 2026-12-01 · **Status**: proposto (tag e bump de manifests ficam com o SWE)

## SemVer

`0.24.0 → 0.25.0` — MINOR na linha documental de releases (manifests permanecem em `0.1.0` até o SWE decidir o bump/tag). Muda comportamento de `GET /api/v1/tasks` (lista o workspace inteiro) e adiciona `assignee_id` opcional e `assignee_name` na resposta; sem migrations SQL.

## Changelog

- `T001` (`#480`): listagem por workspace, filtro `assignee_id`, `assignee_name`, `require_member_in_tx`, escopo por organização em `find_by_assignee_id_in_tx`, contrato DB (`tasks 7 -> 8`, 94 total).
- `T002` (`#481`): `KanbanBoard`/`/tasks` com seletor de status, responsável, filtro e exclusão confirmada, acessíveis.
- `T003` (`#482`): testes Vitest, E2E colaborativo, evidência e artefatos R4/R7.

## Evidência de aceite

Ver `.specify/validations/139-collaborative-workspace-tasks/evidence.md` e `validate.md`.

## Rollback

1. `git revert` explícito do PR do ciclo 139 em `dev` (sem force-push). Sem migrations a desfazer.
