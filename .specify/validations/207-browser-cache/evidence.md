# Evidence — 207 Playwright browser cache

- Base: `github/dev@00655398d`; branch `feat/207-browser-cache`; data: 2026-12-11.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `check_ci_path_policy.py`; `check_ci_canaries.py` + `--self-test`; `check_gate_integrity.py`; `check_deploy_workflows.py` | PASS em todos (oráculo: `all 15 db contract floors intact (159 total)`) | PASS |
| 2 | Parse YAML (ci.yml + rust.yml) | válido | PASS |
| 3 | Diff | 2 arquivos, +19 linhas (steps de cache idênticos nos dois jobs) | PASS |
| 4 | CI remoto: cache miss→save no PR; hit nas runs seguintes | [NV] até o PR — o benefício só se prova na segunda run com a mesma chave | PENDING |
| 5 | ACR independente | [NV] até o PR | PENDING |

Notas: a chave (`playwright-<os>-<hash(bun.lock+package-lock.json)>`) invalida quando a versão do Playwright muda (lockfiles); `restore-keys` parcial só acelera o download do restante — o step `playwright install` permanece e é idempotente, então restore stale nunca quebra o job, no máximo baixa o que faltar.
