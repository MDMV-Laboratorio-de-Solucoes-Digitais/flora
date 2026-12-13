# Test roadmap — 223 WS resync on lag

Scope: FR-001…FR-005. Venues: unitários dos dois lados + leg DB websocket em PG18 descartável.

| # | Step | Expected | Automatable |
|---|---|---|---|
| 1 | Rust unit `test_ws_resync_required_serialization` | `{type:"ResyncRequired",payload:{skipped:42}}` | yes |
| 2 | Frontend unit: `ResyncRequired` mid-session dispara catch-up DM; payload ausente não quebra | listeners chamados p/ cada conversa assinada | yes |
| 3 | `cargo clippy --workspace --all-targets -D warnings` + `cargo test --workspace` | rc=0 | yes |
| 4 | Frontend `bun run check` + `bun run lint` + unit projeto server (arquivo websocket e suíte) | 0 erros; suíte verde | yes |
| 5 | Leg `contract::websocket::db_` (13) em PG18 | 13/13 PASS | yes |
| 6 | `check_gate_integrity.py` | PASS, 170 | yes |

Rollback: reverter os commits (cliente antigo ignora o tipo novo; servidor volta ao warn-only).
