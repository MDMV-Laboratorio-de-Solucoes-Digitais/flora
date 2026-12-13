# Research — 224 multi-node hub

**Evidence confidence (overall): high**

Pergunta decisória: relay central no hub (zero toque nos call sites) é viável e à prova de loop com tag de origem? Critério de parada: leitura de messaging/hub/sites `[EV-local]`.

## Camada por eixo (rota curta)
- Eixo único `fanout-atual` — orquestrador sequencial.

## Achados (leitura 2026-12-13)
1. **Publish existe, subscribe não**: `flora-messaging` publica `Message` em `org:{id}:channel:{id}` via ConnectionManager; nenhum subscribe em todo o workspace. O publish do WS-send (websocket.rs:619) cai no vazio multi-nó.
2. **Sites de evento** publicam só no hub local: channels.rs:242, dms.rs (4 sites), websocket.rs (send + presença), todos via `realtime::publish` síncrono — interceptar via receiver extra do broadcast alcança todos sem tocar neles (NC-1 respondida: relay central).
3. **Loop de relay é o risco central**: sem guarda, A→Valkey→B→(hub local de B)→Valkey ecoaria para C duplicado. Guarda simétrica por origem resolve: sai só origin=self; entra só origin≠self (id por processo).
4. **Envelope hoje não serializa**: `HubEnvelope`/`HubTarget` sem Serialize/Deserialize (payloads já são ambos); adicionar é aditivo e interno (fio Valkey↔Valkey, sem contrato externo).
5. **Presença (NC-2)**: relay uniforme a torna visível entre nós (best-effort); contadores continuam per-node — documentar, não bloquear.
6. `futures` já é dependência do flora-messaging (StreamExt para `on_message()`); subscribe exige `redis::Client` retido (hoje o service guarda só o manager; único call site de construção é o app_state).

## Users & Demand
Consumidor: deployment com ≥2 réplicas flora-api atrás do mesmo Valkey — sockets em nós distintos passam a receber eventos uns dos outros (comportamento idêntico ao mono-nó quando messaging desligado).

## Prior Art
Undo: hub local (015) + ResyncRequired (223) já garantem que perda/reordenação residual se recupera via REST; o relay só transporta envelopes best-effort, sem virar nova autoridade — Postgres continua fonte da verdade.

## Market & Context
N/A externo — desenho local sobre infra existente (Valkey já é capability opcional do Seed).

## Data & Constraints
- Messaging desligado (default Seed) → comportamento atual byte-idêntico (nenhum relay sobe).
- `AppState` não tem padrão de tasks destacadas persistidas hoje — handles guardados no struct, vida útil do processo.
- Sem migration; topic único `flora:hub:v1` (org já vai dentro do envelope e o forward filtra por org — isolamento preservado).

## Evidence Against the Idea
Contra: multi-nó real não existe no Seed (1 VPS) — o relay é maquinaria para um deployment que ainda não há. A favor: é o último resíduo nomeado do Seed, o publish já existe metade do caminho, e o custo é delimitado (uma subscription + duas tarefas finas + tag de origem). Sem ele, escalar horizontalmente quebra realtime silenciosamente.

## Gaps & Open Questions
- A1: subscribe do redis crate via `get_async_pubsub` + `on_message` com reconexão simples (loop + sleep) — provar com Valkey descartável local (2 instâncias de service no mesmo teste ignorado).
- Presença cluster-wide: aceita como best-effort documentada.

## Sources
- `flora-messaging/src/lib.rs`, `flora-api/src/realtime.rs`, `routes/{websocket.rs:619,channels.rs:242,dms.rs}`, `state/app_state.rs:161-190` (leitura 2026-12-13).
