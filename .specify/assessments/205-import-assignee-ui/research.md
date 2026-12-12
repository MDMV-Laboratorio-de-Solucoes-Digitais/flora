# Research — 205 responsável no import pela UI

Fontes primárias (código em dev@e7c4d8837, 2026-12-12):

- `apps/frontend/src/routes/(app)/tasks/+page.svelte`: `assigneeOptions` de `fetchOrganizationMembers()` (`$lib/api/roles.ts`, `GET /api/v1/roles/members`); filtro `task-assignee-filter` e board reusam as opções.
- `importTasksJson` faz parse client-side do arquivo e envia `{ workspace_id, tasks: items }` — a injeção do campo é transformação pura sobre itens já parseados, sem tocar o backend.
- Export CSV já emite `assignee_id` (verificado no handler `export_tasks`) — round-trip por arquivo já funciona; o gap é só affordance na tela para JSON colado/gerado sem o campo.
- Spec 204 (backend) já valida membro da org + `TASK_ASSIGN`; a UI não precisa duplicar guardas — um assignee inválido falha alto no POST como qualquer outro erro de import.
