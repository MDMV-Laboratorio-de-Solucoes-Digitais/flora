# Plan 217 — load generator via GitHub Actions

Base `github/dev@1953262b39`. Assessment: `.specify/assessments/217-load-generator-actions/` (decision `go`, rota curta).

1. **Workflow** (`.github/workflows/load-staging.yml`): `workflow_dispatch` apenas; inputs `rate=5`, `duration_secs=30`, `max_vus=40` (type number); `concurrency: load-staging` sem cancelamento; runner `ubuntu-latest` (standard — grátis em repo público); `timeout-minutes: 15`; `permissions: contents: read`. Steps: checkout@v4 → `grafana/setup-k6-action@v1` → `scripts/load/run-seed-load.sh` com env (`ALLOW_LOAD=1`, base staging fixa, `FLORA_LOAD_TOKEN` de secret, inputs mapeados) → upload-artifact dos JSONs de resultado.
2. **Runbook**: seção no `scripts/load/README.md` — pré-condições (atestação de caps via `docker stats` no host alvo; token org-scoped em secret), como disparar, e a regra de rótulo inalterada.
3. **Evidência local de recusa**: três caminhos exit 2 do harness (sem opt-in; sem token; com token fake e sem k6 no PATH) + YAML parse + validadores verdes. O run real é `[NV]` até o operador atestar caps e provisionar o secret.
4. **Gates/PR**: `check_deploy_workflows.py` (+self-test), `check_ci_canaries.py` (+self-test), `check_ci_path_policy.py`, `check_gate_integrity.py`; PR com tríade.
