# Define — 223 WS resync on lag

## Inputs used
intake.md · research.md · AGENTS.md (hub best-effort; lagging clients recover via REST)

## Problem statement

Quando um cliente WebSocket fica para trás do hub broadcast interno além da capacidade (256), o servidor descarta os eventos intermediários e apenas registra um warn no log: o cliente continua exibindo a conversa com uma lacuna silenciosa — mensagens somem sem sinal, sem resync e sem erro visível — até o próximo fetch manual ou reconnect. O desenho sempre foi "Postgres autoridade, cliente ressincroniza via REST", mas falta o aviso que dispara a ressincronização no meio da sessão.

## Affected users & stakeholders
- Usuário conectado em canal/DM sob carga (perda silenciosa de mensagens).
- Manutenção: gaps hoje são invisíveis também em observabilidade de cliente.

## Evidence of problem (research)
- `RecvError::Lagged(skipped)` → só `tracing::warn!` (websocket.rs:974-976) `[EV-local]`.
- Catch-up completo já existe e só dispara em (re)connect/subscribe (websocket.ts:195,200-204) `[EV-local]`.

## Goals
- Ao detectar Lagged, o servidor avisa o socket afetado (`ResyncRequired` com a contagem perdida).
- O cliente reage rodando exatamente o catch-up de (re)connect (canal ativo + conversas DM assinadas) uma única vez por aviso.
- Nenhuma mudança de persistência, protocolo cliente→servidor ou semântica de entrega.

## Non-Goals
- Replay in-band de eventos perdidos pelo hub (retenção nova).
- Hub multi-nó via Valkey (ciclo próprio, NC-2).
- Mudar capacidade do canal ou o cursor de catch-up.

## Success metrics
- Unit test do cliente: envelope `ResyncRequired` dispara sync do canal ativo e listeners DM.
- Teste Rust: variante serializa como `{type:"ResyncRequired",payload:{skipped}}`; leg websocket DB 13/13.
- Frontend check/lint/unit (projeto server) verdes.

## Cost of inaction
Lacunas silenciosas de mensagens sob carga — corrupção de UI sem diagnóstico para o usuário.

## Constraints
- Protocolo aditivo: tipo novo no enum dos dois lados; cliente antigo ignora (default atual).
- Send best-effort: falha de envio = socket morto → break do loop (fluxo atual).
- Sem nova dependência; sem migration; pisos intactos.

## "Pronto parece"
Sob lag, o cliente afetado ressincroniza sozinho em segundos via REST, como já faz no reconnect. NC-1 respondida (infra existe); NC-2 fora por desenho (multi-nó = ciclo próprio).
