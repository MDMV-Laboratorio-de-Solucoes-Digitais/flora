# Evidence — 206 promote client suite to required gate

- Base: `github/dev@c2484b8ec`; branch `feat/206-client-required-gate`; data: 2026-12-11.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `bun run test:unit -- --run --project client` (worktree) | **15 passed (15)**, 2 arquivos, exit 0 | PASS |
| 2 | `check_ci_path_policy.py` / `check_ci_canaries.py` / `--self-test` / `check_gate_integrity.py` / `check_deploy_workflows.py` | PASS em todos (path-policy 10 checks; canaries PASS; oráculo `all 15 db contract floors intact (159 total)`) | PASS |
| 3 | `git diff --stat` | 1 arquivo, +7 linhas (`.github/workflows/ci.yml`) | PASS |
| 4 | CI remoto `frontend-build` com steps novos (install chromium + client) | [NV] até o PR; é exatamente o que este ciclo prova | PENDING |
| 5 | ACR independente | [NV] até o PR | PENDING |

Contexto: no ciclo 205 a suíte client foi restaurada (9 falhas → 15/15) e a promoção a required ficou registrada como recomendação ao SWE; este ciclo a executa pela via sem troca de contexto — steps dentro do job required existente, mesmo padrão do ciclo 038 (gate-integrity dentro do `rust-build`).
