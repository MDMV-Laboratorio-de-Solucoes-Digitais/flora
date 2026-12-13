# Test roadmap — 222 purge consistency

Scope: FR-001…FR-004. Venues: compilador workspace + PG18 descartável (tmpfs `/var/lib/postgresql`, removido ao fim).

| # | Step | Expected | Automatable |
|---|---|---|---|
| 1 | Grep pós-remoção dos nomes no domínio de arquivos em `*.rs` | zero (exceto homônimos de outros traits e a rota HTTP `delete_file` handler) | yes |
| 2 | `cargo fmt --check` + clippy `-D warnings` + `cargo test --workspace` | todos rc=0 | yes |
| 3 | Leg `contract::files::db_` (10) em PG18 | 10/10 PASS — DELETE vivo via HTTP intacto | yes |
| 4 | `check_gate_integrity.py` | PASS, 170 pisos | yes |

Rollback: reverter os commits de remoção (único efeito seria ressuscitar os caminhos mortos).
