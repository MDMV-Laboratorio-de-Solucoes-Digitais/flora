# Research — 140: Endurecimento do quadro de tarefas

- **Pesquisa externa (Bloco 4a)**: não executada — nenhuma decisão depende de fonte externa. Os quatro problemas são reproduzíveis em código local (`tasks.rs`, `user_repository.rs`, `KanbanBoard.svelte`, `status-patch.svelte.ts`), e o padrão de correção já existe no próprio repositório (`ensure_*_in_org_in_tx`, helpers puros testados no projeto `server` do Vitest).
- **Opções comparadas para o escopo cross-org**:
  1. **Rejeitar o item da lista** quando o `assignee_id` não pertence à org. Rejeitada: apaga dados legados da resposta e esconde a tarefa do dono legítimo.
  2. **Zerar `assignee_id` na leitura**. Rejeitada: a UI perderia a atribuição real sem persistir nada; mutação silenciosa.
  3. **Escopar apenas o nome** (`assignee_name = null`) mantendo `assignee_id` e o fallback neutro na UI. **Escolhida**: corrige o vazamento, preserva a linha e deixa a UI honesta.
- **Opções comparadas para o select**:
  1. Recarregar a lista inteira no erro. Custa uma requisição e recria foco/DOM; descartada.
  2. Aguardar o callback e restaurar o valor persistido quando ele retorna `false`. **Escolhida**: determinística, testável por função pura, sem requisição extra.
- **Padrões reaproveitados**: `PgUserRepository` já é usado dentro da `TenantTx`; `resolveAssigneeLabel` e `statusPatchBody` já são helpers puros cobertos por `tests/unit/kanban.test.ts`; `pt-BR.ts` é a única fonte de strings.
