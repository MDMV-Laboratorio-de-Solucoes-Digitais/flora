# Concept - 155: eventos de update/delete no mesmo alvo de conversa

Aproveita o `HubTarget::Conversation` e o `dm_subscriptions` do ciclo 154. Não há novo canal nem novo socket: os eventos `DirectMessageUpdated`/`DirectMessageDeleted` usam o mesmo payload canônico de DM e o mesmo filtro de participante/organização.

## Decisão

1. **Eventos**: `DirectMessageUpdated` e `DirectMessageDeleted` com `conversation_id` + `DmMessageEventPayload`; update carrega metadados do autor (resposta REST); delete usa os dados da linha encontrada (nome/avatar `None`, suficientes para remover e recalcular preview).
2. **Publicação**: PATCH/DELETE publicam depois do commit, best-effort; 200/204 e DTO não mudam; sem assinantes não falha.
3. **Cliente**: listeners separados de update/delete; update faz upsert por id e mantém `createdAt` (badge “editada”); delete filtra id e recalcula último preview. Nada entra no `messageStore` de canais.
4. **E2E**: Bob edita e exclui a mensagem realtime; Alice vê o conteúdo novo com badge e a remoção sem reload.

## Alternativas rejeitadas

- Reutilizar `NewDirectMessage` para update/delete: obrigaria o cliente a adivinhar a operação e duplicaria linhas.
- Publicar antes do commit: evento poderia referenciar estado inexistente após rollback.
- Assinar todas as conversas: não necessário para a conversa aberta; mantém fanout mínimo.