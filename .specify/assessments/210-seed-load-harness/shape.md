# Shape — 210 seed load harness

Superfícies (sem tocar produto, gates ou CI):

1. `scripts/load/k6-flora-load.js` — cenários `constant-arrival-rate` sobre `/health/ready` + `/api/v1/workspaces` (token org-scoped via env; sem `X-Organization-ID`, que não é input de autorização desde o ciclo 012/209), thresholds A1/A2 do 031, `discardResponseBodies`, sem `sleep`. Parâmetros via `__ENV` com defaults do desenho (rate 5 rps, 30s, VUs 5/40).
2. `scripts/load/run-seed-load.sh` — fail-closed em cada pré-condição ausente: `ALLOW_LOAD=1` obrigatório; alvo explícito obrigatório; denylist de produção (`flora.mdmv.qzz.io`, `flora-api.mdmv.qzz.io`) salvo com `ALLOW_PROD_LOAD=1`; caps `RATE≤50`, `DURATION_SECS≤300`, `MAX_VUS≤100` aplicados ao env do k6; token obrigatório (só fingerprint sha256[:12] impresso); `k6` obrigatório no PATH; saída JSON em `scripts/load/results/k6-<ts>.json` (gitignored); propaga o exit code do k6 (99 = threshold).
3. `scripts/load/README.md` — runbook: pré-condições (alvo 2vCPU/4GB real com caps enforced, gerador off-box, como mintar token org-scoped sem ecoar), execução, leitura dos thresholds, regra de rotulagem `[NV]`, teardown.
4. `.gitignore` — `scripts/load/results/`.
5. `AGENTS.md` — ponteiro de uma linha para o harness na seção de comandos.
