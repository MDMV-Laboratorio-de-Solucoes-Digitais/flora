# Test roadmap — 220 pool-direct sessions

Scope: FR-001…FR-005. Venues: compilador workspace + PG18 descartável (docker tmpfs 127.0.0.1:55432, removido ao fim).

| # | Step | Expected | Automatable |
|---|---|---|---|
| 1 | Census grep pré/post: nomes dos 6 métodos + 2 wrappers em *.rs de core/api/tests | pré: só definições/wrappers mortos/1 teste; pós: zero (exceto except_jti/_in_tx homônimos funcionais) | yes |
| 2 | `cargo fmt --all -- --check` | OK | yes |
| 3 | `cargo clippy --workspace --all-targets -- -D warnings` | rc=0 | yes |
| 4 | `cargo test --workspace` (não-DB) | rc=0 | yes |
| 5 | `cargo test -p flora-tests 'contract::auth::db_' -- --ignored --test-threads=1` com PG18 | 34/34 PASS (piso da leg), incl. rotação com asserção reescrita | yes |
| 6 | `check_gate_integrity.py` | PASS, 170 pisos | yes |

Rollback: reverter os commits de remoção (nenhum consumidor de runtime depende dos métodos).
