# Checklist — 217 load generator via GitHub Actions

- [ ] Workflow manual-only (sem push/PR/agenda), concurrency sem cancel
- [ ] Runner standard `ubuntu-latest`, timeout ≤15m, `contents: read` apenas
- [ ] k6 via `grafana/setup-k6-action@v1`; harness invocado sem modificação
- [ ] Alvo fixo staging; token só via secret; nenhum `ALLOW_PROD_LOAD`
- [ ] Artifact de resultados com `if-no-files-found: warn`
- [ ] Recusas locais exit 2 nos três caminhos (opt-in/token/k6) registradas
- [ ] Validadores verdes (deploy, canaries, path-policy, oráculo 170)
- [ ] README documenta atestação + secret + regra de rótulo
