# Evidence - 181 Tier 4, fatia 1 (T4-181a)

**Ambiente**: worktree `.specify/queue/worktrees/181-ci-tier4`, branch `chore/181-ci-tier4`, 2026-12-08.
**Rótulos**: `[EV]` = comando executado e saída observada nesta data; `[NV]` = não executado / remoto / CI / deploy.

## Identificadores

- `head_commit_id` **local** (base): `c75e413071b3bddf50d28856bf3f626bfdc270b1` [EV: `git rev-parse HEAD`, 2026-12-08].
- `tree_id` **local** (base): `4d685e7c7a6da3fa1444b6ff2212eefde4bbb69a` [EV: `git rev-parse HEAD^{tree}`, 2026-12-08].
- Nenhum PR, merge, tag, release, deploy, promoção `dev→main`, status de check, secret ou alteração de protection foi executado nesta sessão [EV: `git status --short` + escopo da tarefa].

## Matriz passo → comando → saída → veredito

| Passo | Comando / ação | Saída observada | PASS/FAIL | Referência |
|---|---|---|---|---|
| 1 | `git rev-parse HEAD`; `git rev-parse HEAD^{tree}`; `git status --short` | `c75e413071b3bddf50d28856bf3f626bfdc270b1`; `4d685e7c7a6da3fa1444b6ff2212eefde4bbb69a`; apenas os sete arquivos da fatia + `STATE.md` (preexistente do orquestrador) + os quatro artefatos SDD | PASS [EV] | terminal, 2026-12-08 |
| 2 | `python3 -c 'import yaml; [print(p, "OK", len(yaml.safe_load(open(p, encoding="utf-8"))["jobs"]), "jobs") for p in (...seis workflows...)]'` | `.github/workflows/ci.yml OK 1 jobs` / `rust.yml OK 6 jobs` / `docker-staging.yml OK 1 jobs` / `docker-staging-web.yml OK 1 jobs` / `docker-frontend.yml OK 1 jobs` / `docker-production-api.yml OK 1 jobs`; exit 0 (PyYAML 6.0.3) | PASS [EV] | terminal, 2026-12-08 |
| 3 | `python3 scripts/ci/check_gate_proof.py --self-test` | `gate-proof-self-test: PASS`, exit 0. Casos positivos: push (3 jobs), PR (4 jobs). Negativos rejeitados: prova ausente, `state=failure`, tree divergente, `target_url` sem run, check-run com outro SHA, check-run `failure`, PR sem prova de `dependency-review`; ordem after-login, verificar ausente e checkout shallow | PASS [EV] | terminal, 2026-12-08 |
| 4 | `python3 scripts/ci/check_deploy_workflows.py` | `deploy-workflows: PASS` / `ok 4 push-automated, branch-guarded, fail-closed deploy workflows`, exit 0 | PASS [EV] | terminal, 2026-12-08 |
| 5 | `python3 scripts/ci/check_deploy_workflows.py --self-test` | `deploy-workflow-self-test: PASS`, exit 0. As quatro mutações do plano foram isoladas e cada uma produz finding: `gate proof removed` → `canonical gate-proof verifier line is missing or altered`; `gate proof after login` → `gate-proof verifier runs after GHCR login` (e após o guard de webhook); `SHA swapped in verifier` → linha canônica ausente; `tree divergence accepted` → linha canônica ausente | PASS [EV] | terminal + isolamento via import do módulo, 2026-12-08 |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | `gate-integrity: PASS`; `ok job frontend-build present and non-vacuous` / `rust-build` / `db-tests` / `dependency-review`; `ok rust.yml contains 'cargo build --workspace'` / `'cargo test --workspace'`; `ok all 13 db contract floors intact (132 total)`; exit 0 | PASS [EV] | terminal, 2026-12-08 |
| 7 | `python3 scripts/ci/check_ci_path_policy.py` | `ci-path-policy: PASS (10 checks)`; `ok shared set mirrored in rust.yml (12 paths)`; `ok unknown fallback present (26 patterns)`; `ok required checks unchanged`; `ok nightly full run present in both workflows`; exit 0 | PASS [EV] | terminal, 2026-12-08 |
| 8 | Leitura de `ci.yml`/`rust.yml` + saída do passo 6 | `statuses: write` nos quatro required; passo `Publish gate proof` é o último em cada job; nenhum `if:` ou `continue-on-error: true` nos required; `dependency-review` segue PR-only; filtros `shared`/`unknown` e `schedule` intactos | PASS [EV] | terminal + leitura, 2026-12-08 |
| 9 | Leitura dos quatro deploys + saída do passo 4 | linha canônica idêntica em `docker-staging.yml:44`, `docker-staging-web.yml:44`, `docker-frontend.yml:44`, `docker-production-api.yml:44`; `fetch-depth: 0`, `checks: read`, verificador antes de login/build/webhook; gatilhos, branches, tags, webhooks e `cancel-in-progress: false` intactos | PASS [EV] | terminal + leitura, 2026-12-08 |
| 10 | `python3 -c 'for p in (...): compile(open(p).read(), p, "exec")'` | `scripts/ci/check_gate_proof.py syntax OK`; `scripts/ci/check_deploy_workflows.py syntax OK` | PASS [EV] | terminal, 2026-12-08 |
| 11 | Statuses `gate-proof/<tree>/<job>` + check-runs em run real de `dev` | não executado | `[NV]` | — |
| 12 | PR com required GREEN no head exato + ACR + merge em `dev` | não executado | `[NV]` | — |
| 13 | Canário de deploy sem publicar imagem (prova ausente/divergente) | não executado | `[NV]` | — |

## Notas

- Todos os passos locais (1–10) foram executados no head `c75e4130…`; nenhum deles prova estado de runner, GitHub API, branch protection ou deploy.
- A validação ao vivo do verificador usa o endpoint combinado `/commits/{sha}/status` (que vincula os statuses ao SHA) e `/commits/{sha}/check-runs` via `gh api`; a forma exata da resposta em produção é `[NV]` até execução remota.
- PR de fork: token somente-leitura; o passo de prova termina com `::notice::` sem publicar. Isso não altera os SHAs consumidos pelos deploys (`dev`/`main`).
- A ordem "verificador antes de login/build/webhook" é checada estaticamente por `check_deploy_workflows.py` e, em tempo de execução, por `check_gate_proof.py` quando `GITHUB_WORKFLOW_REF` resolve o arquivo do workflow.
- Nenhuma checagem anterior de `check_deploy_workflows.py` foi removida: as 15 mutações originais continuam no self-test, agora com seis adições (21 no total).
- `__pycache__` gerado durante o isolamento de mutações foi removido; a worktree contém apenas os arquivos permitidos e os artefatos deste ciclo.
