# Define — 224 multi-node hub

## Inputs used
intake.md · research.md · specs 015/223 (hub + resync)

## Problem statement

O fan-out realtime é confinado ao processo: com duas réplicas da API atrás do mesmo Valkey, uma mensagem postada num nó nunca chega aos sockets conectados no outro — apesar de já existir publicação no Valkey, não há quem escute. O resultado pré-determinado de qualquer escala horizontal é realtime quebrado em silêncio, com o catch-up REST como rede de segurança tardia a cada reconnect.

## Affected users & stakeholders
- Operador multi-réplica (futuro Grove/Forest ou HA simples).
- Usuários conectados em réplicas distintas (mensagens invisíveis até o próximo fetch).

## Evidence of problem (research)
- Hub `broadcast` in-process; requires same-node delivery (realtime.rs:1-4) `[EV-local]`.
- flora-messaging sem subscribe; publish de WS-send sem consumidor `[EV-local]`.

## Goals
- Envelopes originados em qualquer réplica chegam aos sockets de todas as réplicas (quando messaging ligado), sem duplicação por eco de relay.
- Messaging desligado → comportamento atual idêntico (nenhum relay, nenhum custo).
- Zero toque nos call sites de publish existentes.

## Non-Goals
- Presença autoritativa distribuída (continua best-effort per-node nos contadores).
- Ordenação/dedup de eventos além do guarda de origem (catch-up REST segue a rede).
- Remover o publish legado de `Message` no WS-send (sem assinantes; inofensivo).

## Success metrics
- Teste ignorado com Valkey real: publish do serviço A → subscribe do serviço B recebe o payload; predicados de origem unitários verdes.
- Mono-nó (messaging off) inalterado: suíte workspace + leg websocket verdes.
- Oráculo 170 intacto (nenhum piso novo).

## Cost of inaction
Escalar para 2+ réplicas quebra o realtime silenciosamente — exatamente o resíduo que o checklist do Seed nomeia como aberto.

## Constraints
- Relay só sobe quando `messaging_service` existe (config enabled + conexão ok, degradação atual preservada).
- Canal broadcast local continua a única autoridade de entrega por socket (forward filtra org/subscriptions como hoje).
- Sem migration; fio Valkey é interno (formato livre, versionado no nome do tópico `v1`).

## "Pronto parece"
Duas réplicas com Valkey compartilhado entregam mensagens uma à outra em tempo real, sem duplicar; uma réplica só se comporta como hoje. NC-1 respondida (relay central); NC-2 decidida (presença relayada best-effort, contadores per-node documentados).
