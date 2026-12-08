# Evidência — 177-reconcile-main

- **Data/hora**: 2026-12-08T14:59:26Z (passos 1–4); checks remotos lidos em 2026-12-08.
- **Head fixado**: `25825d42772d7509b2f1f998eda45df01e264a04`
- **Rótulos**: `[EV]` comando executado + saída observada; `[NV]` remoto não observado ao vivo.

| Passo | Ação / comando | Saída observada | Resultado |
|---|---|---|---|
| 1 | `git fetch --all --prune`; `for r in origin/dev origin/main github/dev github/main; do git rev-parse --short "$r"; done` | `origin/dev 7db51dfa4`, `origin/main 25825d427`, `github/dev 7db51dfa4`, `github/main 25825d427` (após fetch) | PASS `[EV]` |
| 2 | `git merge-base --is-ancestor origin/dev 25825d427; git diff --stat origin/dev..25825d427; git rev-parse 25825d427^{tree}` | exit `0`; diff vazio; tree `4d65ef1d1acf1f7bb7130e3aaca9f3cbbf3edd1d` igual ao de `origin/main` e `origin/dev` | PASS `[EV]` |
| 3 | `python3 scripts/ci/check_gate_integrity.py` | `gate-integrity: PASS`; 4 jobs required não vacuos; `all 13 db contract floors intact (129 total)`; exit 0 | PASS `[EV]` |
| 4 | `python3 scripts/ci/check_deploy_workflows.py` | `deploy-workflows: PASS`; `4 push-automated, branch-guarded, fail-closed deploy workflows`; exit 0 | PASS `[EV]` |
| 5 | `gh api repos/MDMV-Laboratorio-de-Solucoes-Digitais/flora/commits/25825d427.../check-runs --jq '...select(name)...'` | `db-tests completed success`, `rust-build completed success`, `frontend-build completed success`, `dependency-review completed success`, todos com `head_sha=25825d427...` | PASS `[EV]` |
| 6 | ACR por agente independente em contexto limpo | veredito e achados registrados no PR (seção ACR) | ver 7.3c |
| 7 | `gh pr merge 687 --merge` após recheque imediato dos contexts | registrado ao final com data/hora e SHA | pendente |
| 8 | `git fetch --all`; `git merge-base --is-ancestor origin/main origin/dev`; `gh pr list --state open --base dev` | registrado ao final | pendente |

## Notas

- Não há superfície UI observável nesta unidade; por isso não há captura de tela. O equivalente é sonda determinística por CLI/API, conforme 0.3 do prompt 80/20.
- `dependency-review` aparece também como `skipped` em execuções antigas do mesmo head; a linha `success` no head exato é a que sustenta o passo 5.
- Nenhum status de check foi alterado por este agente; GREEN é fato da plataforma observado via API.
- Estado de deploy em produção permanece `[NV]`; nenhum agente executou deploy nem mesclou `main`.
