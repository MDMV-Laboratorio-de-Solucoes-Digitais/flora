# Problem — 139: Quadro colaborativo de tarefas por workspace e controles acessíveis WCAG 2.2 AA

1. **Bug funcional de colaboração (`tasks.rs:189`)**: Um membro autenticado em `/tasks` não consegue ver tarefas sem responsável (mesmo logo após criá-las desmarcando "Atribuir a mim") nem tarefas de outros membros do mesmo workspace.
2. **Hardening de query e membership (`task_repository.rs:135`, `tasks.rs:273-448`)**: O fallback sem `workspace_id` pagina antes do filtro de organização, e `get_task`/`update_task`/`delete_task` não revalidam `find_membership_in_tx`.
3. **Barreira de acessibilidade e CRUD incompleto (`KanbanBoard.svelte`, `(app)/tasks/+page.svelte`)**: Usuários de teclado/leitor de tela não conseguem mover tarefas entre colunas (apenas HTML5 drag-and-drop), não visualizam o responsável, não reatribuem/desatribuem nem excluem tarefas pela UI.
