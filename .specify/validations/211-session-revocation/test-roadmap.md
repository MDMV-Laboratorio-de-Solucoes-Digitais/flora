# Test roadmap — 211 revogação de sessões na troca de senha (spec 193)

- Escopo/IDs: spec 193 FR-001…005 (fecha a limitação v1 da spec 191 + advisory CAS da ACR do #795) + abertura §3 sem drenagem dev (0 PRs; #800 já mergeado pelo SWE).
- Pré-condições: worktree própria de `github/dev@d464b18b2`; PG18 descartável p/ contratos.
- Superfícies: HTTP/CLI (sem UI — a página da spec 192 consome o endpoint como está).
- Rollback: revert do merge (assinatura CAS e método novo são internos; resposta HTTP inalterada).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p flora-tests 'contract::auth::db_' -- --ignored` em PG18 fresco | 31 passed (incl. `db_password_change_revokes_other_sessions`) | sim |
| 2 | `cargo test --workspace` | exit 0 (unit/integração não-DB) | sim |
| 3 | `cargo fmt --check` + clippy `-D warnings` + `check_gate_integrity.py` | PASS (piso auth 31, total 161) | sim |
| 4 | Sondas read-only prod | `ok=true` 7/7 | sim |
| 5 | Tríade no PR: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |
