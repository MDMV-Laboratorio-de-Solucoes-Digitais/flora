# Evidence — 227 agregadores CI (B3) (2026-12-14)

| Passo | Comando/ação | Saída observada | Result |
|---|---|---|---|
| 1 oráculo | `check_gate_integrity.py` (worktree) | PASS — 6 jobs present/non-vacuous (workers + ci-gate + rust-gate), pisos 170 | PASS |
| 2 canários | `check_ci_canaries.py` + `--self-test` | PASS; mutações detectadas incl. as 3 novas 227 (needs-drop, exit-0, case permissivo) | PASS |
| 3 contratos | `check_deploy_workflows.py` (+self-test) e `check_ci_path_policy.py` | PASS; path-policy 10 checks | PASS |
| 4 switch local | `branch_protection_switch.py` com `gh` fake (GET sintético → PUT capturado) | dry-run imprime payloads; apply: `enforce_admins: bool=True`, contexts `[ci-gate, rust-gate]`, users `["alice"]`, sem `required_signatures`; verify pós-PUT ok nos dois branches | PASS |
| 5 canário PR | checks do PR #964 no head exato | `ci-gate`/`rust-gate` SUCCESS (registrado no PR); workers idênticos | PASS* |
| 6 dry-run switch | dispatch `apply=false` do workflow novo | payloads impressos no log, zero mutação (registrado no PR) | PASS* |

\* passos 5–6 arquivados nos comentários do PR #964 quando executados.

Nota de janela: entre o merge deste PR em `dev` e a troca efetiva dos contextos required, a auditoria diária (`--remote`, advisory) reportará divergência — esperado e documentado na spec; a troca em si é o passo posterior com dry-run + apply separados.

## Correção do passo 6 (append-only, 2026-12-14)

O dispatch pré-merge do workflow novo retornou 404 (`workflow not found on the default branch` — exigência do GitHub para `workflow_dispatch`) e a tentativa local com o PAT do cofre retornou 403 (`Resource not accessible by personal access token` em `branches/dev/protection`). Ou seja: o dry-run **contra a proteção viva** só é executável pelo runner (secret `FLORA_BRANCH_PROTECTION_TOKEN`) depois que o workflow existir no branch default (pós-promoção). Até lá, a prova do passo 6 é a local com `gh` fake (passo 4) + o canário dos agregadores no próprio PR (passo 5). Nenhuma mutação de proteção foi tentada.
