# Test roadmap — 221 bootstrap FORCE-safe

Scope: FR-001…FR-006. Venues: workspace compilado + PG18 descartável (tmpfs `/var/lib/postgresql`, removido ao fim).

| # | Step | Expected | Automatable |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` + clippy `-D warnings` + `cargo test --workspace` | todos rc=0 | yes |
| 2 | Leg `contract::bootstrap::tests::db_` (13) em PG18 | 13/13 PASS (piso exato) | yes |
| 3 | Ensaio flora_app sem GUC (migrations + script autoritativo em DB fresco): count → bootstrap → bootstrap de novo → count → replace (user real e inexistente) | 0 → created=true → created=false → 1 → true/false; linhas presentes | yes |
| 4 | Catálogo pós-script: donos das 14 funções `flora_*` | todas `flora_secdef` | yes |
| 5 | `check_gate_integrity.py` | PASS, 170 pisos | yes |

Rollback: reverter o PR em dev antes do flip; em ambiente flipado, não-flipar o pool (runbook) — nunca apagar funções em uso.
