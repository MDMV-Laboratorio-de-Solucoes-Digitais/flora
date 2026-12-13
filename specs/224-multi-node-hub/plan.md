# Plan 224 — hub multi-nó via relay Valkey

Base `github/dev` fresca no ato da branch. Assessment: `.specify/assessments/224-multi-node-hub/` (`Verdict: go`, Option 2).

1. **Envelope** (`flora-api/src/realtime.rs`): Serialize/Deserialize em `HubEnvelope`/`HubTarget`/`RealtimeEvent`; campo `origin` + `node_id()` OnceLock; construtores preenchem; predicados `originates_here/elsewhere`; unit tests (round-trip ×2 variantes + predicados).
2. **Messaging** (`flora-messaging/src/lib.rs`): guardar `Option<redis::Client>` (novo construtor `with_client(manager, client)`; `new(manager)` mantido); `HUB_TOPIC`; `publish_hub`; `subscribe_hub` com pump task via `get_async_pubsub` + `on_message` (futures StreamExt já é dep); teste ignorado de round-trip A→B por `FLORA_TEST_VALKEY_URL`.
3. **Wiring** (`flora-api/src/state/app_state.rs`): construir service com client retido; se messaging presente, spawn das duas tarefas relay destacadas; helpers `relay_hub_to_valkey`/`relay_valkey_to_hub` no mesmo arquivo.
4. **Provas**: fmt/clippy/test workspace; teste ignorado contra Valkey descartável docker local; leg websocket DB 13 em PG18; oráculo; PR com tríade.

Rollback: reverter o PR (messaging desligado continua como hoje; o tópico `flora:hub:v1` sem relay é inerte).
