# Roteiro de testes — 177-reconcile-main

- **Data**: 2026-12-08
- **PR**: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/687
- **Base**: `dev` @ 7db51dfa4 · **Head**: `chore/177-reconcile-main` @ 25825d42772d7509b2f1f998eda45df01e264a04
- **Tipo**: GOVERNANÇA (reconciliação de topologia, sem mudança de código)
- **Superfície**: CLI/HTTP — sem UI de produto observável; sondas determinísticas, sem captura de tela

## Escopo

Único objetivo: após o SWE ter mesclado a promoção #686 (`dev → main`), tornar `main` ancestral de `dev` novamente, conforme `documentos/padrao-topologia-git-dev-main.md`. Não há mudança de árvore: `git diff --stat origin/dev..25825d427` é vazio e os três trees são idênticos.

## Pré-condições

- `git fetch --all --prune` executado; `origin/dev`, `origin/main`, `github/dev`, `github/main` reobservados.
- Worktree própria em `.specify/queue/worktrees/177-reconcile-main`, limpa, no head exato do PR.
- Checks obrigatórios observados no head exato (não em head anterior).

## Passos

1. **Ancorar refs e HEAD**: `git rev-parse --short HEAD; git rev-parse --short origin/dev origin/main github/dev github/main`. Esperado: HEAD = PR head; `origin/main` = PR head; `origin/dev` = 7db51dfa4.
2. **Provar que é fast-forward puro**: `git merge-base --is-ancestor origin/dev <head>` → 0; `git diff --stat origin/dev..<head>` → vazio; `git rev-parse <head>^{tree}` == `origin/main^{tree}` == `origin/dev^{tree}`.
3. **Oráculo de gate de merge**: `python3 scripts/ci/check_gate_integrity.py` → PASS, 13 legs / 129 contratos, sem alterar floors.
4. **Contrato de deploy**: `python3 scripts/ci/check_deploy_workflows.py` → PASS, 4 workflows branch-guarded e fail-closed.
5. **Checks remotos no head exato**: `gh api repos/<owner>/flora/commits/<head>/check-runs`, filtrar `frontend-build`, `rust-build`, `db-tests`, `dependency-review` → `completed/success` com `head_sha` igual ao PR head. `workflow_dispatch` não satisfaz.
6. **ACR independente**: revisor em contexto limpo, sem acesso de merge, com veredito e achados registrados no PR.
7. **Merge deliberado**: rechecar os contexts do passo 5 imediatamente antes; `head_commit_id` fixado; `gh pr merge 687 --merge` (sem auto-merge, sem force).
8. **Verificação pós-merge**: `git fetch --all`, `git merge-base --is-ancestor origin/main origin/dev` → 0; `git rev-parse --short origin/dev` == PR head; nenhum PR aberto com base `dev`.

## Automatizabilidade

Todos os passos são automatizáveis por CLI; passo 7 exige decisão deliberada do orquestrador (não auto-merge). Nenhuma UI real envolvida — captura de tela dispensada com justificativa registrada aqui.

## Rollback

Fechar o PR sem mesclar; a topologia permanece com `main` à frente de `dev` e a próxima reconciliação repetition. Não há mudança de árvore, portanto não há rollback de código.
