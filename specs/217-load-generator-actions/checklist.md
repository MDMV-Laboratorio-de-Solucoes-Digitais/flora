# Checklist — 217 load generator via GitHub Actions

- [x] Workflow manual-only (sem push/PR/agenda), concurrency sem cancel
- [x] Runner standard `ubuntu-latest`, timeout ≤15m, `contents: read` apenas
- [x] k6 via `grafana/setup-k6-action@v1`; harness invocado sem modificação
- [x] Alvo fixo staging; token só via secret; nenhum `ALLOW_PROD_LOAD`
- [x] Artifact de resultados com `if-no-files-found: warn`
- [x] Recusas locais exit 2 nos três caminhos (opt-in/token/k6) registradas
- [x] Validadores verdes (deploy, canaries, path-policy, oráculo 170)
- [x] README documenta atestação + secret + regra de rótulo
