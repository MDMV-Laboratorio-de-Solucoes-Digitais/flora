# Test roadmap - 162 trusted proxy hops

Superfície: HTTP/middleware (sem mudança de UI). Capturas de terminal substituem browser-use; nenhuma tela é afetada.
Pré-condições: worktree da branch, Rust 1.98.1, target quente. Rollback: reverter merge (sem migration/dados).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | `cargo test -p flora-core config::app::tests` | default 0; hops 9 rejeitado; hops 8 aceito | sim |
| S2 | `cargo test -p flora-api rate_limit` (unit) | hops=0 ignora XFF; hops=1 usa rightmost; hops=2 usa `len-2`; cadeia curta→peer; lixo filtrado; `x-real-ip` só com hops≥1; IPv6 ok | sim |
| S3 | teste HTTP oneshot no middleware | peer fixo + XFF rotacionado: 6º login = 429 (hops=0); refresh com `x-user-id` rotacionado: 21º = 429 | sim |
| S4 | `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` | exit 0 | sim |
| S5 | `python3 scripts/ci/check_gate_integrity.py && python3 scripts/ci/check_deploy_workflows.py` | PASS/PASS | sim |
| S6 | CI remota do PR (frontend-build, rust-build, db-tests, dependency-review) no head exato | todos GREEN observados via `gh` | sim |

Evidência por passo em `evidence.md` (comando → saída → PASS/FAIL).
