# Roteiro de testes — reconciliação 179 (main → dev)

- **Data**: 2026-12-08
- **Base**: `dev` @ f62841c4f · **Head**: `chore/179-reconcile-main` @ merge de `origin/main` a523f7dc2
- **Tipo**: GOVERNANÇA — reconciliação de topologia por merge, sem mudança de árvore
- **Superfície**: CLI/HTTP; sem UI observável, portanto sem captura de tela

## Escopo

Após o SWE mesclar a promoção #693 em `main`, `main` deixou de ser ancestral de `dev`. Este roteiro prova que o merge de `main` em `dev` restaura a ancestralidade sem alterar arquivos, sem perder trabalho alheio e sem disparar deploy por agente.

## Passos

1. `git fetch --all --prune`; fixar `origin/main` e `origin/dev`.
2. `git merge-base --is-ancestor origin/main origin/dev` → 1 antes do merge.
3. `git diff --stat origin/dev..HEAD` → vazio (árvore idêntica); `git log --oneline -2` → merge commit sobre f62841c4f.
4. Gates locais autoritativos: `python3 scripts/ci/check_gate_integrity.py` → PASS (13 legs / 131 contratos); `python3 scripts/ci/check_deploy_workflows.py` → PASS; `python3 scripts/ci/check_deploy_workflows.py --self-test` → PASS; `python3 scripts/ci/check_ci_path_policy.py` → PASS (10 checks).
5. Checks remotos obrigatórios no head exato do PR: `frontend-build`, `rust-build`, `db-tests`, `dependency-review` → `completed/success`, via API da plataforma.
6. ACR independente em contexto limpo, com veredito e achados registrados no PR.
7. Recheque imediato dos contexts e `gh pr merge --merge` (sem auto-merge, sem force).
8. Pós-merge: `git fetch --all`, `git merge-base --is-ancestor origin/main origin/dev` → 0; nenhum agente mesclou `main` nem executou deploy.

## Rollback

Fechar o PR sem mesclar; a topologia volta ao estado pré-reconciliação. Não há mudança de árvore, logo não há rollback de código.
