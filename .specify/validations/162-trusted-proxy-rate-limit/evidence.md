# Evidence - 162 trusted proxy hops

Execução local em worktree dedicada a partir de `github/dev@a79c62a116`, 2026-12-06. Superfície HTTP/middleware (sem UI): capturas de terminal; nenhum passo exige browser-use.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| S1 | `cargo test -p flora-core trusted_proxy_hops` | `3 passed, 57 filtered out` (default 0, cap 8 aceito, 9 rejeitado) | PASS | terminal |
| S2 | `cargo test -p flora-api rate_limit` (unit) | `resolve_*` 8 testes: hops0 ignora XFF, hops1 rightmost, hops2 `len-2`, cadeia curta→peer, lixo filtrado, x-real-ip só com hops, IPv6, loopback | PASS | terminal |
| S3 | mesmo comando (oneshot HTTP) | login hops=0: 5×200 + 6º 429 com XFF rotacionado; hops=1: idem com direita fixa; refresh: 20×200 + 21º 429 com `x-user-id` rotacionado | PASS | terminal |
| S4 | `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; `cargo deny check bans licenses sources` | fmt exit 0; clippy exit 0; testes 170 passed / 122 ignored / 0 failed; deny `bans ok, licenses ok, sources ok` | PASS | terminal |
| S5 | `python3 scripts/ci/check_gate_integrity.py`; `python3 scripts/ci/check_deploy_workflows.py` | `gate-integrity: PASS` (12 pisos, 121 contratos); `deploy-workflows: PASS` (4 workflows) | PASS | terminal |
| S6 | CI remota do PR (frontend-build, rust-build, db-tests, dependency-review) | `[NV]` até o PR abrir; verificado no head exato antes do merge | PENDENTE | — |

Correções durante a execução (antes do PR): `Option<ConnectInfo>` não implementa extractor no Axum 0.8 → peer lido de `req.extensions()`; `HeaderMap::insert` (unused-results) → `from_iter` com `HeaderName`; probe HTTP usa POST; clippy `missing_const_for_fn`/`unnecessary_wraps` corrigidos. Nenhum gate foi relaxado.
