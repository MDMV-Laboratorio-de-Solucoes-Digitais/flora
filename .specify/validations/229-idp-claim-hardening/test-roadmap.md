# Test roadmap — 229 IdP claim hardening (spec 211)

Head sob teste: `feat/229-idp-claim-hardening` (base `github/dev@3643cb9f92`).
Pré-condições: PostgreSQL 18 descartável (banco fresco `flora_229`), Bun, Rust local (CI usa 1.98.1).
Rollback: reverter o merge do PR (nenhum estado persistido novo; piso de testes inalterado).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p flora-tests 'contract::auth::db_' -- --ignored --test-threads=1` (ambas envs PG) | **34 passed / 0 failed** — contrato claim-ausente estendido assevera sessão nil persistida + fase não-mapeada com fallback nil completo | sim |
| 2 | `cargo test --workspace` (units) | PASS incl. units novas de `validate()` (reservados rejeitados, nome comum aceito) e extractor do 227 | sim |
| 3 | `cargo fmt --all -- --check` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo deny check bans licenses sources` | exit 0 | sim |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | PASS (**166 total**, pisos inalterados) | sim |
| 5 | `bun run check && bun run lint && bun run test:unit -- --run --project server && bun run build` | exit 0; unit server **159** (AuthState 6/6 incl. caso novo de login) | sim |
| 6 | Capturas antes/depois | **N/A justificado**: nenhuma superfície visual muda (`login()` só deixa de reter `workspaceId` stale; validado por unit) | não (dispensa registrada) |

Evidência em `evidence.md` (tabela passo→comando→saída→PASS/FAIL) com head SHA do código.
