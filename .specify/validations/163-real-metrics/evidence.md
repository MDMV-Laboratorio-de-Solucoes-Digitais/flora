# Evidence - 163 real metrics

Execução local em worktree dedicada a partir de `github/dev@2a2cafd7f5`, 2026-12-06. Superfície HTTP/middleware (sem mudança de UI): capturas de terminal; browser-use não se aplica.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| S1 | `cargo test -p flora-api metrics::` | `render_emits_legacy_lines_and_zero_initialised_series` PASS + middleware oneshot PASS (3 passed no filtro) | PASS | terminal |
| S2 | `cargo test -p flora-api routes::health` | 3 passed (llms.txt ×2 + metrics legado via `render()`) | PASS | terminal |
| S3 | oneshot (em S1) | POST login 200×2 contados; GET inexistente 404 contado; `/health` e `/metrics` excluídos; total=3; in-flight volta a 0 | PASS | terminal |
| S4 | `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; `cargo deny check bans licenses sources` | fmt exit 0; clippy exit 0; testes 176 passed / 122 ignored / 0 failed; deny `bans ok, licenses ok, sources ok` | PASS | terminal |
| S5 | `check_gate_integrity.py`; `check_deploy_workflows.py`; `check_endpoints.py --self-test` | PASS (12 pisos, 121 contratos); PASS (4 workflows); self-test PASS | PASS | terminal |
| S6 | CI remota do PR (frontend-build, rust-build, db-tests, dependency-review) no head exato | `[NV]` até o PR abrir; observado via `gh` antes do merge e registrado em comentário no PR | PENDENTE | — |

Correções durante a execução (antes do PR): resultados de `fetch_add` vinculados (`let _previous`), classificadores `const fn`, `render()` com `writeln!` (clippy `format_push_string`/`write_with_newline`), `Arc::clone` explícito, teste síncrono de `render()` virou `#[tokio::test]` (pool sqlx exige contexto Tokio). Nenhum gate foi relaxado.
