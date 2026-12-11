# Test roadmap — 215 eventos de auditoria de autenticação (spec 197)

- Escopo/IDs: spec 197 FR-001…005 (advisory da ACR #801 + gap de observabilidade P1 do ROADMAP) + abertura §3: PR #812 drenado como fila do SWE intocada (required verdes), sem PRs para `dev/`.
- Pré-condições: worktree própria de `github/dev@86bcb2b99`; PG18 descartável p/ contratos.
- Superfícies: HTTP/CLI + logs estruturados (tracing) — sem superfície de usuário nova.
- Rollback: revert do merge (um campo aditivo na resposta; eventos `info!` removidos juntos).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p flora-tests 'contract::auth::db_' -- --ignored` em PG18 fresco | 31 passed (assert novo `revoked_sessions == 1`; contratos anti-oracle intactos) | sim |
| 2 | `cargo test --workspace` | exit 0 | sim |
| 3 | `cargo fmt --check` + clippy `-D warnings` + `check_gate_integrity.py` | PASS (161 pisos; piso auth inalterado em 31) | sim |
| 4 | Sondas read-only prod | `ok=true` 7/7 | sim |
| 5 | Tríade no PR: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |
