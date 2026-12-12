# Test roadmap — 203 workspace export (spec 190)

- Escopo/IDs: FR-001…007 da spec 190 (export JSON completo de workspace, membership-gated, uma TenantTx, loops sem truncamento); assess `190-workspace-export` com `Veredito: go`.
- Pré-condições: worktree própria `.specify/queue/worktrees/203-workspace-export` de `github/dev@042f30e64`; PG18 descartável para o leg.
- Superfície: HTTP/CLI (backend-only v1) — `N/A — sem superfície de usuário nova` (capturas não se aplicam; sondas HTTP via contratos).
- Rollback: revert do merge (sem migration; handler aditivo).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p flora-tests 'contract::workspace::db::db_' -- --ignored --test-threads=1` em PG18 fresco | 5 passed (3 existentes + export membro completo + negações) | sim |
| 2 | `cargo fmt --all -- --check` + `cargo clippy --workspace --all-targets -- -D warnings` | PASS exit 0 | sim |
| 3 | `python3 scripts/ci/check_gate_integrity.py` | PASS — 15 pisos / 159 total derivados dinamicamente | sim |
| 4 | Tríade no PR: CI head exato + ACR independente | required SUCCESS; sem blocker determinístico | parcial (ACR) |

Fora de escopo v1: UI de export (follow-up), bytes de arquivos, DMs, import do JSON, streaming.
