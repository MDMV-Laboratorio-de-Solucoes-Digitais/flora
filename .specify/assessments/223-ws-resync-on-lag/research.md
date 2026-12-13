# Research — 223 WS resync on lag

**Evidence confidence (overall): high**

Pergunta decisória: sinalizar resync ao cliente resolve o resíduo, ou é preciso replay/multi-nó? Critério de parada: leitura do loop do hub + client `[EV-local]`.

## Camada por eixo (rota curta)
- Eixo único `hub-lag-catchup` — orquestrador sequencial.

## Achados (leitura 2026-12-13)
1. **Servidor**: loop principal do socket (websocket.rs:960-978) — `RecvError::Lagged(skipped)` apenas `tracing::warn!`; o gap é invisível ao cliente. `eventos` perdidos são uma faixa do broadcast (capacidade 256); Postgres permanece autoridade e o catch-up REST por cursor existe (canais: `?after=`; DMs: snapshot por conversa).
2. **Frontend (NC-1 respondida: sim)** — já existe catch-up completo disparado no (re)connect: canal ativo via `syncMissedMessages(activeChannelId)` (websocket.ts:195,283) e DMs via `dmCatchupListeners` × `dmSubscriptions` (:200-204) consumidos pela página de DMs (:611). Falta só o gatilho mid-session.
3. **Multi-nó (NC-2 respondida: fica fora)** — `flora-messaging` tem `publish` para Valkey mas nenhuma subscrição/fan-in para o hub hoje; hub multi-nó é desenho próprio (pub/sub + dedupe + presença distribuída), ciclo separado.
4. Testes existentes: unidade WS no cliente (`tests/unit/websocket.test.ts`), unitários no módulo Rust, leg DB `contract::websocket::db_` (piso 13).

## Users & Demand
Consumidor: cliente conectado que perde eventos sob carga — hoje exibe conversa com lacuna silenciosa até interagir/reconectar. O sinal transforma lacuna silenciosa em resync imediato pelo caminho já provado.

## Prior Art
Catch-up por cursor (ciclo 015) + presença best-effort documentam o modelo "Postgres autoridade, hub best-effort, cliente ressincroniza". Este ciclo fecha o elo que faltava nesse desenho: o aviso do gap.

## Market & Context
N/A externo.

## Data & Constraints
- Mensagem nova no enum `WsServerMessage` (tag `ResyncRequired`, payload `{skipped}`) — aditiva; clientes antigos ignoram tipo desconhecido (frontend atual cai no default do switch — verificar).
- Envio best-effort no loop: se o socket morreu, o `break` segue o fluxo atual de fechamento.
- Nenhuma mudança de protocolo cliente→servidor nem de persistência.

## Evidence Against the Idea
Contra: lag é raro (capacidade 256, consumo rápido) — o sinal pode nunca disparar em uso real. A favor: quando dispara, hoje é corrupção silenciosa de UI; o custo do sinal é uma variante de enum + um case. Replay in-band (servidor reenviando eventos perdidos) exigiria reter envelopes — memória/estado novo para um caso raro; o catch-up REST já é o mecanismo projetado.

## Gaps & Open Questions
- A1: o case novo no cliente não pode quebrar envelopes desconhecidos atuais (default seguro) — unit test do client prova.
- Hub multi-nó: candidato explícito ao próximo ciclo (subscribe Valkey → hub local).

## Sources
- `flora-api/src/realtime.rs`, `routes/websocket.rs:72-166,960-978`, `apps/frontend/src/lib/api/websocket.ts:185-359,408-446`, `routes/(app)/dms/+page.svelte:605-618`, `flora-messaging/src/lib.rs:47-100` (leitura 2026-12-13).
