# Checklist 210 — Seed load harness

- [ ] Script k6 com thresholds A1/A2 e correções C2 do 031 (sem sleep, discardResponseBodies)
- [ ] Runner recusa sem `ALLOW_LOAD=1` (k6 não executa)
- [ ] Runner recusa alvo de produção sem `ALLOW_PROD_LOAD=1`
- [ ] Runner recusa RATE/DURATION/VUs acima dos caps e valores não numéricos
- [ ] Runner recusa sem token e sem k6 no PATH; token nunca impresso (só fingerprint)
- [ ] Corrida com stub: invoca k6 com script/--out corretos e propaga exit code
- [ ] Resultados sob `scripts/load/results/` gitignored
- [ ] Runbook com pré-condições, regra `[NV]` e teardown
- [ ] `check_ci_path_policy.py` + oráculo verdes (nenhum espelho quebrado)
