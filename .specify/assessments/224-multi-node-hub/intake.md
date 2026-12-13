# Idea Intake: hub realtime multi-nó via Valkey (subscribe + relay)

- **Slug**: 224-multi-node-hub
- **Created**: 2026-12-13
- **Source**: resíduo (5) do checklist SEED — "hub multi-nó autoritativo"; investigação do ciclo 223
- **Type**: new-capability
- **Desvios**: rota curta — 1 eixo sequencial sem spawn (`fanout-atual`); define/shape compactos; decide integral.

## Idea (as captured)

> Resíduos: purge↔DB, replay WS, hub multi-nó. [purge fechado na 222; replay fechado na 223; resta o hub]

## Restated

O hub realtime é in-process por nó: sockets conectados a réplicas diferentes não recebem eventos uns dos outros. Existe publish para o Valkey (flora-messaging) mas nenhum subscribe — eventos multi-nó se perdem no vazio. A pergunta: qual desenho mínimo distribui envelopes entre nós reusando a infra existente?

## Origin & Context

- **Raised by**: checklist SEED item 5; desenho investigado no ciclo 223 (relay com tag de origem)
- **Trigger**: último resíduo de robustez do Seed endereçável em código

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — o relay precisa tocar os call sites de publish, ou dá para interceptar no hub local?]
- [NEEDS CLARIFICATION: NC-2 — presença vira cluster-wide ou permanece per-node documentada?]
