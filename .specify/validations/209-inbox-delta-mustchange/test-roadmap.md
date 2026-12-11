# Test roadmap — 209 INBOX delta + must_change_password (spec 191)

- Escopo/IDs: (a) delta de INBOX desde a triagem 208 — único item novo `INBOX-soberania-cloudflare-config` (dono Autonoma/SWE; sintoma reverificado, recibo no repo Soberania Digital); (b) spec 191 `must_change_password` backend v1 (FR-001…007, assess `go`).
- Pré-condições: worktree própria de `github/dev@065b53f20`; PG18 descartável p/ contratos.
- Superfícies: HTTP/CLI (backend v1; UI de troca forçada fora — follow-up registrado) + documentos de triagem (sem superfície).
- Rollback: revert do merge (migration aditiva com default false; endpoint aditivo).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p flora-tests 'contract::auth::db_' -- --ignored` em PG18 fresco | 30 passed (incl. `db_password_change_clears_must_change_flag`) | sim |
| 2 | `cargo test -p flora-tests 'contract::rbac::db::db_' -- --ignored` | 7 passed (provisionamento intacto c/ flag) | sim |
| 3 | `cargo fmt --check` + clippy `-D warnings` + `check_gate_integrity.py` | PASS (piso auth 30, total 160) | sim |
| 4 | Sondas read-only prod/staging + curl do delta soberania | ok=true ×2; 308/404 reproduzidos | sim |
| 5 | Tríade no PR: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |
