# Shape — 190 workspace export

Decisões de desenho:

1. **Autorização = membership** (não OrgAdmin): segue o precedente do export de tarefas; membro já lê todo o conteúdo via API paginada — o export não amplia acesso, só conveniência. Não-membro → 403; cross-org → 422 pelo guard existente.
2. **JSON único com attachment** (`flora-workspace-<id>-export.json`), espelhando os headers do export de tarefas; uma chamada, uma `TenantTx`, ordenação determinística `created_at ASC, id ASC`.
3. **Completude por construção:** tasks via `list_all_for_export_in_tx` (já sem paginação); mensagens via keyset `find_by_channel_id_after_in_tx` em loop; arquivos via loop de paginação de 100; notas via `list_by_workspace_in_tx` (Vec).
4. **Exclusões explícitas:** conteúdo deletado (semântica dos repos), bytes de arquivos (metadados + checksum), DMs (não são do workspace).
5. **Backend-only na v1:** consumidor é a API (scripts/admins); botão de UI fica como follow-up P1 registrado, sem bloquear o valor de portabilidade.
