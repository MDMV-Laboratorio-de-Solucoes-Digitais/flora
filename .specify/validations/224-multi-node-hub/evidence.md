# Evidence — 224 multi-node hub (2026-12-13)

Roadmap: `test-roadmap.md`. Diff de código: 3 arquivos (+318/−13) — `realtime.rs` (origin+serde+predicados+testes), `flora-messaging/lib.rs` (subscribe/publish hub + teste ignorado), `app_state.rs` (with_client + relays).

| Step | Observed | Result |
|---|---|---|
| 1 unit realtime | 7 testes do módulo verdes incl. round-trips e predicados here/elsewhere | PASS |
| 2 Valkey real | redis:7-alpine descartável (127.0.0.1:56379): teste ignorado `hub_publish_subscribe_roundtrip_between_services ... ok` (publish A → subscribe B) | PASS |
| 3 workspace | clippy rc=0 (após ajustes pedantic registrados no converge); `cargo test --workspace` rc=0 | PASS |
| 4 leg websocket | PG18 descartável: 13 passed; 0 failed (piso 13 exato), container removido | PASS |
| 5 oráculo | `gate-integrity: PASS` — 15 legs / 170 pisos | PASS |

Nota: uma primeira rodada workspace falhou por literais `AppState` de teste sem o campo novo de handles — resolvido pelo desenho de tarefas destacadas (converge), sem tocar arquivos de teste.
