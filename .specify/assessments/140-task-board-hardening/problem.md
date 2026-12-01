# Problem — 140: Endurecimento do quadro de tarefas

1. **Vazamento de metadado cross-org (`tasks.rs`)**: o enriquecimento de `assignee_name` não é escopado pela organização da sessão. Em linhas legadas/corrompidas (gravadas antes das guardas BOLA de 045/139), o nome de um usuário de outra organização aparece na resposta de `GET /api/v1/tasks` e `GET /api/v1/tasks/{id}`.
2. **Estado otimista inconsistente (`KanbanBoard.svelte`)**: falha de `PATCH` (403/404/409/500) deixa o `<select>` mostrando um status/responsável que o servidor não aceitou; o usuário acredita que a mudança foi aplicada.
3. **Identificador cru na UI (`status-patch.svelte.ts`, `tasks/+page.svelte`)**: quando o nome não é resolvido, o cartão/filtro exibe um UUID truncado em vez de um rótulo humano.
4. **Acessibilidade do fluxo destrutivo**: ao cancelar/confirmar a exclusão inline o foco é perdido (usuário de teclado precisa re-navegar o quadro); mensagens de erro/sucesso não são anunciadas por leitor de tela.
