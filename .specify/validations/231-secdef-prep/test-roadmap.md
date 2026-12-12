# Test roadmap — 231 SECURITY DEFINER prep (spec 213)

Head sob teste: `feat/231-secdef-prep` (base `github/dev@98f642b56b`).
Pré-condições: PostgreSQL 18 descartável fresco (`flora_231` — a migration nova precisa aplicar do zero), Rust local (CI usa 1.98.1).
Rollback: reverter o merge do PR; em DB já migrado, dropar as 7 funções com migration compensatória (sqlx é append-only).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p flora-tests 'contract::tenant_isolation::db_' -- --ignored --test-threads=1` (ambas envs PG) | **10 passed / 0 failed** — incl. `db_secdef_lookups_without_guc`: sob role não-dono sem GUC, SELECT direto = 0 linhas, funções resolvem, hash só na função de password-auth, role sem grant negado, owner = `flora_secdef` | sim |
| 2 | `cargo test -p flora-tests 'contract::auth::db_' -- --ignored --test-threads=1` | **34 passed / 0 failed** (regressão dos callers religados: callback, password-login, select-org, refresh) | sim |
| 3 | `cargo fmt --all -- --check` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo test --workspace` | exit 0 | sim |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | PASS com `tenant_isolation` 10 e total **167** | sim |
| 5 | Capturas antes/depois | **N/A justificado**: backend-only (migration + SQL de repositório), nenhuma superfície de usuário muda | não (dispensa registrada) |

Evidência em `evidence.md` (tabela passo→comando→saída→PASS/FAIL) com head SHA do código. O flip de credencial (passo 2 do ADR-0006) permanece Tier-4/SWE — este roadmap não o executa.
