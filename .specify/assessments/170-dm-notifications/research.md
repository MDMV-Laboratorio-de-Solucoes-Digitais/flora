# Research - 170

## Opções

1. **Reutilizar `Mention`/`Reply`.** Rejeitada: semântica errada e o label da UI mentiria; também misturaria dedup com notificações de outros fluxos.
2. **Nova `NotificationType::DirectMessage` (escolhida).** Exige migração para estender o CHECK de `event_type` (o banco usa uma lista fechada) e atualizar `Display`/`FromStr`/label do frontend. O dedup existente por `(user_id, event_type, target_id)` onde não lida funciona usando `target_id = conversation_id`: no máximo uma não lida por conversa, sem spam por mensagem.
3. **Notificar dentro da transação da mensagem.** Rejeitada: acopla a escrita primária a uma side effect. Seguir o padrão de canais: transação própria depois do commit, best-effort com `tracing::warn` em erro.

## Detalhes verificados

- A central já renderiza `targetUrl` seguro; `SAFE_ROUTE_PREFIXES` precisa incluir `/dms`.
- O índice parcial único de não lidas já garante o dedup (`ON CONFLICT DO NOTHING` em `create_in_tx`).
- O par pode ter o mesmo usuário em várias orgs; a notificação é escopada pela org da conversa.
