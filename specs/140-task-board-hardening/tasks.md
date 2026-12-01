# Tasks — 140: Endurecimento do quadro de tarefas

- [x] **T001** `[140-task-board-hardening]` Backend: `PgUserRepository::find_member_names_in_tx` (join `memberships`, escopo `organization_id`), `enrich_tasks_in_tx`/`enrich_task_in_tx` recebendo `org_id`, contrato `db_task_list_hides_cross_org_assignee_name` e lockstep `tasks 8 -> 9` / `95 total`.
  - Aceite: contrato RED antes do fix (nome cross-org presente) e GREEN depois (`assignee_name` nulo, `assignee_id` preservado, membro da org ainda resolvido); `check_gate_integrity.py` PASS.
- [x] **T002** `[140-task-board-hardening]` Frontend: helpers puros (`resolveAssigneeLabel` sem UUID, `resolveSelectOutcome`), `KanbanBoard.svelte` com callbacks `Promise<boolean>`, restauração de select em falha, foco devolvido no fluxo de exclusão, `aria-busy`; `(app)/tasks/+page.svelte` com retorno booleano, fallback sem UUID e banners `role="alert"`/`role="status"`; chaves i18n.
  - Aceite: `bun run check` 0/0, `bun run lint` 0, `bun run test:unit -- --run --project server` verde.
- [x] **T003** `[140-task-board-hardening]` Testes e evidência: Vitest dos helpers novos; E2E Playwright com auditoria WCAG 2.2 AA sem achados; `test-roadmap.md`, `evidence.md`, `validate.md` e `release.md` (`0.25.0 -> 0.25.1`).
  - Aceite: suíte unit verde, E2E 4+ passed e `0` achados axe; artefatos R4/R7 presentes.
