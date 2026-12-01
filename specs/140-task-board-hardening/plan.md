# Plan — 140: Endurecimento do quadro de tarefas

## Arquitetura da Mudança

1. **Backend (`flora-core`, `flora-api`, `flora-tests`)**:
   - `flora-core/src/repositories/user_repository.rs`: `find_member_names_in_tx` (inherent `impl PgUserRepository`) retorna `HashMap<Uuid, String>` a partir de `users JOIN memberships` filtrado por `organization_id`; ids vazios → mapa vazio.
   - `flora-api/src/routes/tasks.rs`: `enrich_tasks_in_tx(pool, executor, org_id, tasks)` e `enrich_task_in_tx(pool, executor, org_id, task)` usam o novo método; os quatro call sites (`list_tasks`, `create_task`, `get_task`, `update_task`) passam `org_id`.
   - `flora-tests/src/contract/tasks.rs`: `db_task_list_hides_cross_org_assignee_name` cria a linha legada via `PgTaskRepository::create_in_tx` em transação crua do pool (bypass da API) com `assignee_id` de outra organização.
   - Lockstep: `.github/workflows/rust.yml` (`tasks ... 9`), `scripts/ci/check_gate_integrity.py` (`FLOORS["tasks"] = 9`), `AGENTS.md` (tasks 9; 95 total).
2. **Frontend (`apps/frontend`)**:
   - `pt-BR.ts`: `tasks.unknownAssignee` ("Responsável indisponível") e `tasks.you` ("Você").
   - `status-patch.svelte.ts`: `resolveAssigneeLabel(task, options, unassignedLabel, unknownLabel)`; `resolveSelectOutcome(ok, persisted, attempted)`.
   - `KanbanBoard.svelte`: props `onStatusChange`/`onAssigneeChange`/`onDeleteTask` → `Promise<void>` (falha = exceção capturada); handlers `async` restauram o select via `resolveSelectOutcome`; `aria-busy={busy}`; `id` estável no botão "Excluir" + `tick()` para devolver foco após cancelar/confirmar.
   - `(app)/tasks/+page.svelte`: `changeStatus`/`changeAssignee`/`deleteTask` → `Promise<void>` com catch/throw separado da recarga; flag `isMutating` para `busy`; fallback sem UUID; banners `role="alert"`/`role="status"`.
   - `tests/unit/kanban.test.ts` (ou arquivo novo): casos dos dois helpers novos.
3. **Evidência**: `test-roadmap.md`, `evidence.md`, `validate.md`, `release.md` (`0.25.0 -> 0.25.1`, PATCH documental).

## Ordem

`T001` (backend + contrato + lockstep) → `T002` (frontend) → `T003` (testes + evidência + R4/R7). `T001` e `T002` podem rodar em paralelo (paths disjuntos) após o scaffold SDD.
