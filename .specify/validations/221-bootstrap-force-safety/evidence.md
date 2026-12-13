# Evidence — 221 bootstrap FORCE-safe (2026-12-13)

Roadmap: `test-roadmap.md`. Diff de código: 5 arquivos (migration nova, bootstrap.rs, config/bootstrap.rs, main.rs, bootstrap_tenant_roles.sql).

| Step | Observed | Result |
|---|---|---|
| 1 fmt/clippy/test workspace | fmt OK; clippy `-D warnings` rc=0 (após extrair helper/struct — ver converge); `cargo test --workspace` rc=0 | PASS |
| 2 leg bootstrap | PG18 descartável: `contract::bootstrap::tests::db_` **13 passed; 0 failed** em 180s (piso 13 exato) | PASS |
| 3 ensaio flora_app sem GUC | DB fresco + todas as migrations + script autoritativo; login `flora_app`: `count_before=0` → bootstrap `created=t` c/ ids → 2ª chamada `created=f` (nulls) → `count_after=1` → `replace_ok=true`, `replace_missing=false`; verificação superuser: user com hash novo, 1 session, 1 membership | PASS |
| 4 catálogo | 14 funções `flora_*` públicas, todas com owner `flora_secdef` | PASS |
| 5 oráculo | `gate-integrity: PASS` — 15 legs / 170 pisos | PASS |

`[NV]` CI remoto no head exato do PR e ACR (tríade). O flip operacional em si segue ato do SWE (staging primeiro, com canary).
