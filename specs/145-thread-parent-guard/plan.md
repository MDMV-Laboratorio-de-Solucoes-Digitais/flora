# Plan - 145

1. `flora-api/src/routes/channels.rs`: guarda de `thread_id` na tenant tx.
2. `flora-tests/src/contract/messaging.rs`: 5 contratos novos (pai inexistente, soft-deleted, cross-org, outro canal, aninhada) com contagem zero.
3. `flora-api/src/routes/websocket.rs`: mesmo helper no caminho WS (erro `INVALID_THREAD`).
4. `.github/workflows/rust.yml` + `scripts/ci/check_gate_integrity.py`: piso messaging 6 -> 11 (101 total).
4. Docs de contagem (README/AGENTS) 93 -> 96 contratos.
5. Evidência: `cargo test` filtrado (com Postgres 18), gate script, fmt/clippy/build; artefatos R4/R7.
