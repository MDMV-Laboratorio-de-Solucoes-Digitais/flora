# Spec 223 — ResyncRequired quando o hub WS atrasa (Lagged)

Assessment: `.specify/assessments/223-ws-resync-on-lag/` (decision `Verdict: go`, Option 2).

## Objetivo
Fechar o resíduo "replay WS além do catch-up": quando o receptor do hub de um socket perde eventos por lag, o servidor avisa esse socket e o cliente roda o catch-up REST já existente — em vez de exibir lacuna silenciosa até o próximo reconnect.

## Requisitos
- FR-001: nova variante `WsServerMessage::ResyncRequired { skipped: u64 }` (serialização adjacente `{type, payload}` como as demais).
- FR-002: no loop do socket, `RecvError::Lagged(skipped)` passa a: manter o warn com `skipped` + enviar `ResyncRequired{skipped}` via `send_ws_response`; falha de envio encerra o loop pelo fluxo atual de socket morto (break). Nenhum outro caminho muda.
- FR-003: cliente (`websocket.ts`): union ganha `{type:'ResyncRequired'; payload?: {skipped?: number}}`; o case no `onEnvelope` executa o mesmo catch-up do handler de `open` — extrair helper único `runCatchup()` usado pelos dois gatilhos: canal ativo → `syncMissedMessages(activeChannelId)`; cada `dmCatchupListener` × cada `dmSubscriptions`.
- FR-004: testes: (a) Rust unit — serialização de `ResyncRequired` produz `{type:"ResyncRequired",payload:{skipped:N}}`; (b) frontend unit (`websocket.test.ts`) — envelope `ResyncRequired` após open dispara os listeners de catch-up DM das conversas assinadas (e não quebra com payload ausente).
- FR-005: sem mudança de protocolo cliente→servidor, persistência, capacidade do hub (256) ou cursor de catch-up; cliente antigo com tipo desconhecido cai no comportamento atual (ignora).

## Critérios de aceite
- Unit tests novos verdes; `cargo clippy/test --workspace` rc=0; frontend `bun run check` + unit server verdes.
- Leg DB `contract::websocket::db_` 13/13 em PG18 descartável.
- Oráculo PASS (170).

## Não-objetivos
Replay in-band/retenção de envelopes; hub multi-nó/Valkey; presença distribuída; mudar HUB_CAPACITY ou o cursor `after`.

## Preservado (declarado)
Catch-up de reconnect/subscribe, dedupe por upsert no store, isolamento por org no forward, demais variantes do enum.
