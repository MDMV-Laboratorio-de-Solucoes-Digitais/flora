# Clarify — 139: Quadro colaborativo de tarefas por workspace e controles acessíveis WCAG 2.2 AA

1. **Comportamento de `GET /api/v1/tasks` sem `workspace_id`**: Mantido o comportamento de listar tarefas atribuídas ao `assignee_id` informado (ou `auth.user_id` quando omitido), agora com `WHERE organization_id = $1` direto no SQL de `find_by_assignee_id_in_tx` antes do `LIMIT`.
2. **Semântica tri-state de `assignee_id` em `PATCH /api/v1/tasks/{id}`**: Já implementada no backend (`omit` = manter, `null` = limpar, `"<uuid>"` = atribuir). O frontend envia `{"assignee_id": null}` quando o usuário seleciona `""` (`Sem responsável`).
3. **Permissões de leitura de membros (`GET /api/v1/roles/members`)**: Requer `OrgRead`/`OrgAdmin`; caso um usuário sem `OrgRead` acesse `/tasks`, `fetchOrganizationMembers().catch(() => [])` degrada graciosamente para o usuário atual (`authState.user`) + `task.assignee_name` retornado pelo backend.

**Ambiguidades abertas:** `0`.
