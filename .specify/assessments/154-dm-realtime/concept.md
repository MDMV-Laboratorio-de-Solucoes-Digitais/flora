# Concept - 154: realtime de DMs sobre o hub existente

O hub em processo já entrega eventos de canal a sockets da mesma instância. Para DMs, o alvo deixa de ser `channel_id` e passa a ser `conversation_id`, mas o mecanismo de fanout, o contrato de envelope e o `WsClient` continuam os mesmos.

## Decisão de desenho

1. **Alvo tipado**: `HubEnvelope.target = HubTarget::Channel(id) | Conversation(id)`. `HubEnvelope::new` continua criando alvos de canal, então `channels.rs` não muda. Um novo construtor `for_conversation` cobre DMs.
2. **Evento próprio**: `RealtimeEvent::NewDirectMessage { conversation_id, message: DmMessageEventPayload }`. Não reutilizar `MessageEventPayload` (que carrega `channel_id`/`thread_id` e obrigaria campos nulos).
3. **Assinatura explícita**: `SubscribeDm`/`UnsubscribeDm` e `dm_subscriptions` separados de `subscriptions`. A validação usa `PgDmRepository::find_for_participant_in_tx` dentro de tenant; um não participante recebe `FORBIDDEN` e não entra no conjunto.
4. **Publicação best-effort**: o handler REST publica depois do commit. Sem assinantes não é erro; falha de publicação não altera o 201. O REST continua autoritativo; o socket é otimização.
5. **Frontend**: `WsClient` mantém um `Set` de conversas e listeners; reenvia assinaturas no `open`. Eventos de DM não entram no `messageStore` de canais. A página assina a conversa selecionada, deduplica por `id`, atualiza preview/contagem e marca leitura quando a mensagem é do par.
6. **Recuperação**: REST lista a conversa no mount; não há catch-up incremental de DM neste ciclo. Um evento perdido (socket lag) aparece na próxima recarga, sem perder mensagens persistidas.

## Alternativas rejeitadas

- Reutilizar `channel_id` com o UUID da conversa: mistura autorização de canal e DM e torna o vazamento dependente de colisão.
- Assinar todas as conversas do usuário: aumenta fanout e contagem sem necessidade para a conversa aberta; fica como evolução se o selo global precisar ser empurrado.
- Publicar antes do commit: um evento poderia apontar para mensagem inexistente em caso de rollback.
