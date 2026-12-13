# Shape — 224 multi-node hub

## Option 1 — Não fazer nada (documentar limitação single-node)
Appetite: `small` (zero). O resíduo segue aberto e escalar quebra realtime em silêncio. Rejeitada: metade do caminho (publish) já existe e o custo é delimitado.

## Option 2 — Relay bidirecional com tag de origem (recommended)
Envelope ganha `origin` (uuid do processo) + Serialize/Deserialize. Com messaging ligado, o AppState sobe duas tarefas: (out) receiver extra do hub local → publica JSON no tópico `flora:hub:v1` apenas envelopes `origin==self`; (in) subscribe no tópico → desserializa → publica no hub local apenas `origin!=self`, com reconexão simples (sleep 5s entre tentativas). Nenhum call site muda. Testes: round-trip/predicados unitários + teste ignorado com Valkey real (2 serviços). Appetite: `medium` (budget: flora-messaging subscribe/publish_raw, relay no app_state/realtime, testes).
- Trade-offs: presença passa a aparecer entre nós (contadores seguem per-node); relay pode lagar sob rajada (best-effort, ResyncRequired cobre os sockets).
- Rabbit holes: reconexão do pubsub (loop simples resolve); ordem de eventos inter-nós ≈ ordem de publish (Postgres continua autoridade p/ ordenação final via catch-up).
- O que derruba: Valkey real recusar o subscribe pattern — provado no teste ignorado local antes do merge.

**Recommended option:** Option 2 — relay de hub via Valkey com guarda de origem simétrica.

## Option 3 — Publish direto nos call sites (async) + subscribe fan-in
Trocar cada `realtime::publish` por publish local+Valkey assíncrono nos handlers. Appetite: `medium`. Espalha a preocupação por 8+ sites e muda assinaturas síncronas — o relay central alcança o mesmo com toque zero. Rejeitada.

## Fora do shape (Out of scope da recomendada)
Presença autoritativa; ordenação global; remover publish legado de Message; múltiplos tópicos por org; UI.

## Assumptions to Validate
- A1: `get_async_pubsub` + `on_message` funcionam no Valkey real com o redis crate atual (teste ignorado local).
- A2: guarda de origem elimina ecos (predicados unitários + raciocínio A→B→C no analyze).
