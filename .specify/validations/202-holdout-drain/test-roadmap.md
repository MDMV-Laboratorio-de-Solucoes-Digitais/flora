# Test roadmap — 202 holdout surplus audit + fixes

- Escopo/IDs: `HOLDOUT-202a` (CORREÇÃO): a suíte holdout WS8 (`flora-tests/src/holdout/`, mergeada via #747 no ciclo 190) nunca foi reexecutada após os ciclos 166/195; a branch preservada `impl/flora-holdout` (triage 189) aguardava ciclo próprio de drenagem. Este ciclo audita a equivalência impl×dev, executa a suíte no head atual e corrige o que estiver vermelho.
- Pré-condições: worktree própria `.specify/queue/worktrees/202-holdout-drain` de `github/dev@bb6aa8424`; PostgreSQL 18 descartável (container de auditoria local, DB `flora_202_check`).
- Superfícies: CLI/testes (sem UI) — `N/A — sem superfície de usuário`.
- Rollback: revert do merge (fixes pequenos e isolados em auth/oidc + testes).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Auditoria de equivalência `impl/flora-holdout` × `github/dev` (diff por arquivo + inventário de testes) | delta real nomeado (nada presumido) | sim |
| 2 | `cargo test -p flora-tests holdout` (plain) | baseline registrada; pós-fix 6 passed/0 failed/9 ignored | sim |
| 3 | `cargo test -p flora-tests holdout -- --ignored --test-threads=1` em PG18 fresco | 9/9 passed pós-fix | sim |
| 4 | `cargo test -p flora-tests 'contract::auth::db_' -- --ignored --test-threads=1` | 29/29 (piso novo) | sim |
| 5 | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `check_gate_integrity.py` | PASS (157 total após bump auth 28→29) | sim |
| 6 | Tríade no PR: CI head exato + ACR independente | required SUCCESS; sem blocker | parcial (ACR) |

Fora de escopo: apagar a branch preservada `impl/flora-holdout` (intocável §2 — conteúdo já está na dev via #747; razão atualizada no ledger), wiring da suíte holdout nos pisos do gate (desenho independente por construção), demais suítes além do leg auth.
