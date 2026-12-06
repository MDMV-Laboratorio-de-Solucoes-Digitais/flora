# Evidence - 163 real metrics

Execução local em worktree dedicada a partir de `github/dev@2a2cafd7f5`, 2026-12-06. Superfície HTTP/middleware (sem mudança de UI): capturas de terminal; browser-use não se aplica.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| S1 | `cargo test -p flora-api metrics::` | `render_emits_legacy_lines_and_zero_initialised_series` PASS + middleware oneshot PASS (3 passed no filtro) | PASS | terminal |
| S2 | `cargo test -p flora-api routes::health` | 3 passed (llms.txt ×2 + metrics legado via `render()`) | PASS | terminal |
| S3 | oneshot (em S1) | POST login 200×2 contados; GET inexistente 404 contado; `/health` e `/metrics` excluídos; total=3; in-flight volta a 0 | PASS | terminal |
| S4 | `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; `cargo deny check bans licenses sources` | fmt exit 0; clippy exit 0; testes 176 passed / 122 ignored / 0 failed; deny `bans ok, licenses ok, sources ok` | PASS | terminal |
| S5 | `check_gate_integrity.py`; `check_deploy_workflows.py`; `check_endpoints.py --self-test` | PASS (12 pisos, 121 contratos); PASS (4 workflows); self-test PASS | PASS | terminal |
| S6 | CI remota do PR #578 no head `6a6e60cab` | required SUCCESS (frontend-build, rust-build, db-tests, dependency-review); advisory e2e/supply-chain SUCCESS; CLEAN — comentário de evidência no PR #578 (2026-12-06) | PASS | terminal/gh |

Correções durante a execução (antes do PR): resultados de `fetch_add` vinculados (`let _previous`), classificadores `const fn`, `render()` com `writeln!` (clippy `format_push_string`/`write_with_newline`), `Arc::clone` explícito, teste síncrono de `render()` virou `#[tokio::test]` (pool sqlx exige contexto Tokio). Nenhum gate foi relaxado.

## Round ACR 1 (2026-12-06)

Revisor independente: veredito `incorrect` com 1 Critical — merge retido até correção.

| Achado | Correção | Prova |
|---|---|---|
| C-1: primeira amostra colada na linha `# TYPE` (exposição imparseável) | `render()` reescrito com `writeln!` por linha (HELP/TYPE/amostras) | teste `render_emits_...` com asserções de linha exata p/ as 6 famílias + ausência de `counterflora`/`gaugeflora`/`histogramflora` PASS |
| H-1: testes mascaravam C-1; sem prova de FR-002/004/005/006 | asserções exatas (pool/uptime), tabela de classificadores, fronteira de bucket (50_000_000 vs +1ns), guard sob pânico (tarefa com JoinError), preflight CORS fora da layer metrics | 7 testes em `metrics::tests` PASS |
| M-1: `_count` derivado da soma de requests (bucket > count transitório) | `duration_count` próprio, incrementado primeiro no `observe_duration`; `render` carrega buckets antes do count | teste de fronteira PASS |
| M-2: HELP/TYPE de família nunca emitida (pool) | família única `flora_db_pool_connections{state=...}`; HELP de capability corrigido p/ "enabled in this process" | asserções `state="size/idle/active"` PASS |
| L-1: preflight CORS fora da contagem | layers de metrics movidas para fora do CORS em `routes/mod.rs` | teste de composição com preflight OPTIONS contado PASS |
| L-2/L-3: composição do `other`; `/llms.txt` contado | documentado no doc do módulo | — |
