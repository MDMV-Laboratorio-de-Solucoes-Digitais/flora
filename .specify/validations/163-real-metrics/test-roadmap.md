# Test roadmap - 163 real metrics

Superfície: HTTP/middleware (sem mudança de UI). Capturas de terminal; browser-use não se aplica (nenhuma ação observável em tela muda).
Pré-condições: worktree da branch, Rust 1.98.1, target quente. Rollback: reverter merge (sem migration/dados).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | `cargo test -p flora-api metrics::` | `render()` contém linhas legadas, HELP/TYPE uma vez, séries zeradas presentes, pool/uptime coerentes | sim |
| S2 | `cargo test -p flora-api routes::health::tests` | teste legado migrado passa via `render()`; llms.txt intacto | sim |
| S3 | oneshot do middleware | 2×POST 200 + 1×GET 404 contam; `/metrics` e `/health*` excluídos; in-flight volta a 0 | sim |
| S4 | `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo deny check bans licenses sources` | exit 0 | sim |
| S5 | `python3 scripts/ci/check_gate_integrity.py && python3 scripts/ci/check_deploy_workflows.py && python3 scripts/deploy/check_endpoints.py --self-test` | PASS ×3 | sim |
| S6 | CI remota do PR no head exato (required checks) | todos GREEN observados via `gh` | sim |

Evidência por passo em `evidence.md` (comando → saída → PASS/FAIL).
