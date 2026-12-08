# Test roadmap - 181 Tier 4, fatia 1: prova de gate (T4-181a)

**Data**: 2026-12-08 · **DoD**: topo de `.specify/memory/STATE.md` (bloco 5, ciclo 181)
**Base**: `origin/dev@c75e413071b3bddf50d28856bf3f626bfdc270b1` · **branch**: `chore/181-ci-tier4`
**Worktree**: `.specify/queue/worktrees/181-ci-tier4`

## Escopo

Provar que um deploy usa o **mesmo SHA e a mesma árvore** dos required checks: cada required job publica um status não-required `gate-proof/<tree>/<job>` somente após sucesso; os quatro deploy workflows executam `scripts/ci/check_gate_proof.py` antes de login/build/webhook e falham fechado quando a prova falta ou diverge. Não há superfície HTTP nem UI observável. A superfície é CLI/git/`gh`, GitHub Actions (statuses/check-runs via API) e os arquivos versionados.

Fora desta fatia (não implementar, não testar aqui): agregador `if: always()`, pools de cache, mudança de protection/contextos required, secrets novos, deploy real, promoção `dev→main`, `workflow_run`, alteração de filtros `shared`/`unknown`, `ci.yml` schedule, README/AGENTS.md e artefatos SDD de outros ciclos.

## Pré-condições

1. Worktree isolada, com apenas os arquivos permitidos alterados.
2. Python 3 stdlib (PyYAML apenas no passo 2), `git`, `gh` (modo ao vivo).
3. `--self-test` não chama rede; os passos remotos seguem `[NV]` até execução ao vivo.
4. Nenhum status de check, required context, proteção, secret, deploy ou tag foi alterado por esta fatia.

## Passos

| # | Ação | Resultado esperado | Superfície | Automatizável? |
|---|---|---|---|---|
| 1 | `git rev-parse HEAD`; `git status --short` | HEAD `c75e4130…`; somente a fatia + artefatos SDD (mais `STATE.md` do orquestrador) | CLI/git | sim |
| 2 | Parse YAML dos seis workflows com PyYAML | `ci.yml` 1 job, `rust.yml` 6 jobs, quatro deploys 1 job cada; nenhum erro | CLI | sim |
| 3 | `python3 scripts/ci/check_gate_proof.py --self-test` | `gate-proof-self-test: PASS`: push ok; PR ok; prova ausente/falha/tree divergente/SHA trocado/check-run errado rejeitados; ordem after-login e checkout shallow rejeitados | CLI | sim |
| 4 | `python3 scripts/ci/check_deploy_workflows.py` | `deploy-workflows: PASS`; 4 deploys branch-guarded, fail-closed **e** com prova antes do login | CLI | sim |
| 5 | `python3 scripts/ci/check_deploy_workflows.py --self-test` | `deploy-workflow-self-test: PASS`; quatro mutações nomeadas (prova removida, prova depois do login, SHA trocado, tree divergente aceito) com exit 1 e nenhuma checagem anterior removida | CLI | sim |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | `gate-integrity: PASS`; 4 required intactos, 13 legs / 132 | CLI | sim |
| 7 | `python3 scripts/ci/check_ci_path_policy.py` | `ci-path-policy: PASS`; filtros `shared`/`unknown`, schedules e required inalterados | CLI | sim |
| 8 | Revisão estática de `ci.yml`/`rust.yml` | `statuses: write` nos quatro required; passo de prova é o último; nenhum `if:`/step-level ou `continue-on-error`; `dependency-review` permanece PR-only; nenhum contexto required alterado | CLI/leitura | sim |
| 9 | Revisão estática dos quatro deploys | linha canônica do verificador idêntica, `fetch-depth: 0`, `checks: read`, antes de login/build/webhook; gatilhos, branches, tags, webhooks e `cancel-in-progress: false` intactos | CLI/leitura | sim |
| 10 | Mutações em cópia temporária fora do checkout | nenhuma mutação aceita; worktree intacta; coberta pelo passo 5 e pela função pura `evaluate()` do passo 3 | CLI | sim |
| 11 | Observar statuses `gate-proof/<tree>/<job>` e check-runs de um run real em `dev` | três proof statuses em push (`dependency-review` N/A) com `state=success` no SHA/tree exatos; verificador aceita no deploy | `gh` / CI remota | sim (remoto) — `[NV]` |
| 12 | PR: required GREEN no head exato + ACR independente + merge em `dev` | quatro required `completed/success`; revisão adversária registrada; merge sem force-push | `gh` | sim (remoto) — `[NV]` |
| 13 | Canário de deploy (sem publicar imagem) com prova ausente/divergente | job falha antes de login/build/webhook; nenhum deploy real executado | `gh` / CI remota | `[NV]` — fora do escopo deste subagente |

## Rollback

Reverter o commit/PR desta fatia em `dev`, restaurando os sete arquivos de código/workflow; reexecutar os passos 3–7. Não alterar branch protection, contextos required, secrets, deploy, cache nem promoção `dev→main` como parte do rollback.

## Ressalvas

- O verificador falha fechado se o deploy começar antes da publicação das provas; não há `workflow_run`, agregador ou espera nesta fatia, por decisão do plano aprovado.
- PR de fork recebe token somente-leitura; o passo de publicação registra `::notice::` e não publica prova. Isso não afeta os SHAs de deploy (`dev`/`main`), que são os consumidores da prova.
- Estado remoto/CI/deploy permanece `[NV]` até leitura ao vivo; gates locais verdes não provam check remoto.
