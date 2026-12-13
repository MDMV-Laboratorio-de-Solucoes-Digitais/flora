# Evidence — 223 WS resync on lag (2026-12-13)

Roadmap: `test-roadmap.md`. Diff de código: 3 arquivos (+58/−6) — `routes/websocket.rs` +18, `websocket.ts` +25/−6, `websocket.test.ts` +21.

| Step | Observed | Result |
|---|---|---|
| 1 serialização Rust | `test_ws_resync_required_serialization ... ok` na suíte `websocket` (18 testes do módulo) | PASS |
| 2 dispatch cliente | `websocket.test.ts`: 15 passed (novo teste de ResyncRequired mid-session + payload ausente incluídos) | PASS |
| 3 workspace Rust | clippy `-D warnings` rc=0; `cargo test --workspace` rc=0 | PASS |
| 4 frontend gates | `bun run check` 0 erros/warnings; `bun run lint` limpo (após mover `runCatchup` ao bloco privado); unit server completo 160 passed (32 arquivos) | PASS |
| 5 leg websocket | PG18 descartável: `contract::websocket::db_` **13 passed; 0 failed** (piso 13 exato), container removido | PASS |
| 6 oráculo | `gate-integrity: PASS` — 15 legs / 170 pisos | PASS |

Nota: nenhum lockfile mudou (`bun install --frozen-lockfile` sem alterações).
