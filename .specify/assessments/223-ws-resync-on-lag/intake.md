# Idea Intake: sinal de resync ao cliente quando o hub WS atrasa (Lagged)

- **Slug**: 223-ws-resync-on-lag
- **Created**: 2026-12-13
- **Source**: resíduo (5) do checklist SEED — "replay WS além do catch-up"; prompt de orquestração do operador
- **Type**: fix
- **Desvios**: rota curta — 1 eixo sequencial sem spawn (`hub-lag-cathcup`); define/shape compactos; decide integral.

## Idea (as captured)

> Resíduos: purge↔DB, replay WS, hub multi-nó. [lista do operador; purge↔DB fechado na spec 222]

## Restated

Quando o hub broadcast interno retém um receptor lento (Lagged), o servidor hoje só registra um warn — o cliente nunca sabe que perdeu eventos e fica com lacuna até o próximo fetch/reconnect. A pergunta: o resíduo se fecha avisando o cliente para rodar o catch-up que já existe, ou exige replay de eventos no próprio WS?

## Origin & Context

- **Raised by**: checklist SEED item 5 (OBJETIVO.md), investigado neste ciclo
- **Trigger**: último resíduo endereçável em código neste ciclo foi o purge (222); este é o próximo da fila

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — o frontend já tem catch-up disparável sob demanda (canal+DM) reutilizável pelo sinal?]
- [NEEDS CLARIFICATION: NC-2 — hub multi-nó entra junto ou fica ciclo próprio (Valkey pub/sub sem subscribe hoje)?]
