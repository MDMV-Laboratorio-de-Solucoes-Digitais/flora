# Evidence — 200 README/AGENTS drift closing

- Head base: `github/dev@492bed37e`; branch `feat/200-readme-agents-drift`; worktree `.specify/queue/worktrees/200-readme-drift`.
- Venue: CLI/HTTP headless (sem superfície de UI — `N/A — sem superfície de usuário`).
- Data: 2026-12-10.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `python3 scripts/ci/check_gate_integrity.py` (worktree) | `gate-integrity: PASS` — 4 required não-vácuos; `all 15 db contract floors intact (156 total)` | PASS |
| 2 | `check_ci_path_policy.py`; `check_ci_canaries.py --self-test`; `check_deploy_workflows.py` + `--self-test` | PASS em todos (exit 0) | PASS |
| 3 | Existência dos 36 paths citados no novo `AGENTS.md` | `missing: []`; README sem `14 DB-gated legs`/`145 contracts`; ponteiro ao oráculo presente; AGENTS sem enumeração hardcoded de pisos | PASS |
| 4 | `FLORA_WEB_URL=https://flora.mdmv.qzz.io FLORA_API_URL=https://flora-api.mdmv.qzz.io python3 scripts/deploy/check_endpoints.py --timeout 8` | `ok=true`, probes `web_root/web_config/api_health/api_ready/api_metrics/api_bootstrap/cors_preflight` = 200 (exit 0). Nota: 1ª sondagem da sessão retornou web=0 transitório; reexecução imediata + `curl` = 200 em tudo | PASS |
| 5 | `git diff --check`; `git status` da worktree | limpo; apenas `AGENTS.md`, `README.md` e artefatos do ciclo 200 | PASS |
| 6 | CI remoto + ACR no PR | [NV] até a abertura do PR; registrado no corpo do PR | PENDING |

Contexto de abertura (sessão `orch-20261210T2145-seed200-readme-drift`): drenagem do PR #772 (`dev→main`, head `492bed37e`) com required SUCCESS ao vivo → fila do SWE, intocado; branches `impl/*` preservadas por decisão registrada (triage 189); `origin/dev` (Forgejo) defasado — base usada `github/dev`.
