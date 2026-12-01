# Intake — 140: Endurecimento do quadro de tarefas (achados ACR do ciclo 139)

- **Slug**: `140-task-board-hardening`
- **Data**: 2026-12-01
- **Origem**: achados advisory das duas rodadas de Agentic Code Review do ciclo 139 (escalation `#484`, comentários `#483`/`#484`) cruzados com auditoria direta do código em `github/dev@12c39da0fc` no Bloco 2.
- **Problemas observados**:
  1. `flora-api/src/routes/tasks.rs` (`enrich_tasks_in_tx`, `enrich_task_in_tx`) resolve `assignee_name` via `PgUserRepository::find_by_ids_in_tx`/`find_by_id_in_tx`, que consultam `users` sem juntar `memberships`: uma linha legada com `assignee_id` de outra organização vaza o `display_name` cross-org (ACR `#483` rodada 1).
  2. `KanbanBoard.svelte` (`handleStatusSelect`, `handleAssigneeSelect`) chama `onStatusChange`/`onAssigneeChange` sem aguardar o resultado; quando o `PATCH` falha, o `<select>` continua exibindo o valor otimista enquanto o estado persistido é outro (ACR `#484` rodada 2).
  3. `resolveAssigneeLabel` devolve `task.assignee_id` cru (UUID) quando não há enriquecimento/opção, e `loadMembersBestEffort` usa o UUID do usuário atual como rótulo de fallback (ACR `#484` rodada 2).
  4. Cancelar/confirmar a exclusão inline remove o foco do botão acionador e as mensagens de erro/sucesso não são regiões vivas (ACR `#483` rodada 1 / `#484` rodada 2).
- **Apetite**: `small` — sem migrations SQL, sem novas dependências, sem mudança de contrato HTTP (apenas endurecimento de leitura e de UI).
