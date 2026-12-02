# Plan - 145

1. `flora-api/src/routes/channels.rs`: guarda de `thread_id` na tenant tx.
2. `flora-tests/src/contract/messaging.rs`: 3 contratos novos com checagem de contagem zero.
3. `.github/workflows/rust.yml` + `scripts/ci/check_gate_integrity.py`: piso messaging 6 -> 9.
4. Docs de contagem (README/AGENTS) 93 -> 96 contratos.
5. Evidência: `cargo test` filtrado (com Postgres 18), gate script, fmt/clippy/build; artefatos R4/R7.
