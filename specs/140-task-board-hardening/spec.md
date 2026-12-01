# Spec — 140: Endurecimento do quadro de tarefas (responsável, selects e exclusão)

## Contexto

O ciclo 139 entregou o quadro colaborativo de tarefas, mas o Agentic Code Review apontou quatro lacunas não bloqueantes: o nome do responsável é resolvido sem escopo de organização (`flora-api/src/routes/tasks.rs`), os `<select>` de status/responsável não revertem quando o `PATCH` falha (`KanbanBoard.svelte`), o rótulo cai para UUID cru (`status-patch.svelte.ts`, `tasks/+page.svelte`) e o fluxo de exclusão perde o foco e não anuncia resultados por leitor de tela.

## Requisitos Funcionais

- **FR-001 (`T001`)**: `GET /api/v1/tasks`, `GET /api/v1/tasks/{id}`, `POST /api/v1/tasks` e `PATCH /api/v1/tasks/{id}` devem resolver `assignee_name` apenas para usuários com membership na organização da sessão. Tarefa cujo `assignee_id` aponta para usuário de outra organização (linha legada) deve retornar `assignee_name: null` e manter `assignee_id` inalterado; nomes de membros continuam resolvidos.
- **FR-002 (`T001`)**: novo `PgUserRepository::find_member_names_in_tx(conn, organization_id, ids) -> Result<HashMap<Uuid, String>>` com `JOIN memberships`; os dois helpers de enriquecimento passam a receber `org_id`.
- **FR-003 (`T001`)**: novo contrato PG18 `db_task_list_hides_cross_org_assignee_name` elevando o piso `tasks` `8 -> 9` (`94 -> 95` total) em lockstep (`rust.yml`, `check_gate_integrity.py`, `AGENTS.md`).
- **FR-004 (`T002`)**: `resolveAssigneeLabel` nunca devolve UUID: usa `assignee_name`, depois a opção da org, depois `unknownLabel` (`tasks.unknownAssignee`); sem `assignee_id` devolve `unassignedLabel`. O fallback do usuário atual em `loadMembersBestEffort` usa nome/e-mail e, na ausência de ambos, `tasks.you` — nunca o UUID.
- **FR-005 (`T002`)**: callbacks de status/responsável devolvem `Promise<void>` e sinalizam falha lançando a exceção após exibir a mensagem; em falha o `<select>` volta ao valor persistido da tarefa, e o quadro recarrega do servidor apenas quando a mutação foi aceita.
- **FR-006 (`T002`)**: cancelar a exclusão inline devolve o foco ao botão "Excluir" do mesmo cartão e confirmar move o foco para `#task-board` (ou `#task-list-title` quando o cartão é o último); banners de erro/sucesso são `role="alert"`/`role="status"`; o quadro expõe `aria-busy` durante mutação em voo (`isMutating`).
- **FR-007 (`T003`)**: cobertura Vitest `server` dos helpers novos (`resolveAssigneeLabel`, `resolveSelectOutcome`) e E2E Playwright mantendo `0` achados WCAG 2.2 AA; evidência e capturas versionadas em `.specify/validations/140-task-board-hardening/`.

## Não-objetivos

- Migrations SQL, mudança de contrato HTTP (status/erros), decisão `403` vs `404` cross-org, rate limiting por IP/proxy, tema escuro e E2E com `PATCH` forçado a falhar.
