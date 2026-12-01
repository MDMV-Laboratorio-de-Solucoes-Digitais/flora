# Research — 141: Gestão de mensagens do próprio autor e autoria escopada à organização

- **Pesquisa externa (Bloco 4a)**: não executada — nenhuma decisão depende de fonte externa. O contrato da API (`edit_message`/`delete_message`, autoria obrigatória, `MessageUpdated`/`MessageDeleted` no WS) já está implementado e verificado no código local; o gap é de superfície e de escopo de leitura.
- **Opções comparadas para o escopo da autoria**:
  1. Manter `find_by_ids` (global) e aceitar o vazamento legado. Rejeitada: mesma classe de defeito corrigida em `tasks.rs` no ciclo 140; barato de corrigir agora.
  2. Escopar por `memberships` fora da transação (pool + `org_id` explícito). Funciona, mas mantém a leitura fora do seam `TenantTx` (ADR-0005).
  3. Escopar por `memberships` **dentro** da `TenantTx`, com enriquecimento antes do commit. **Escolhida**: alinha defesa em profundidade e mantém o contrato de resposta.
- **Opções comparadas para a UI**:
  1. Edição inline na própria linha, com Salvar/Cancelar, e exclusão com confirmação inline. **Escolhida**: consistente com o padrão já usado no quadro de tarefas (ciclo 139/140), sem modal.
  2. Modal/drawer dedicado. Rejeitada: mais superfície, mais a11y, sem ganho.
- **Padrões reaproveitados**: helpers puros testáveis no projeto `server` do Vitest (`resolveSelectOutcome`, `resolveAssigneeLabel`); `MessageStore.upsertMessage/removeMessage`; `role="alert"`/`role="status"`; foco devolvido por id estável; `format()` de i18n.
