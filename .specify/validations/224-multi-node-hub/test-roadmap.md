# Test roadmap — 224 multi-node hub

Scope: FR-001…FR-005. Venues: unitários + Valkey descartável + PG18 descartável.

| # | Step | Expected | Automatable |
|---|---|---|---|
| 1 | Unit realtime: round-trip serde (NewMessage, PresenceChanged) + predicados here/elsewhere | PASS | yes |
| 2 | Ignorado flora-messaging vs Valkey real descartável: publish serviço A → subscribe serviço B recebe | payload igual em ≤5s | yes (env) |
| 3 | `cargo clippy --workspace --all-targets -D warnings` + `cargo test --workspace` | rc=0 (mono-nó/messaging-off inalterado) | yes |
| 4 | Leg `contract::websocket::db_` (13) em PG18 | 13/13 PASS | yes |
| 5 | `check_gate_integrity.py` | PASS, 170 (teste ignorado fora das legs —zero churn de piso) | yes |

Rollback: reverter o PR (sem relay, o hub volta a ser local-only; tópico `flora:hub:v1` fica inerte).
