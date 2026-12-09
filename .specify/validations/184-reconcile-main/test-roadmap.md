# Roteiro de testes — reconciliação 184 (main → dev)

- **Data**: 2026-12-09
- **Base**: `dev` @ 8cef95cb5 · **Head**: `chore/184-reconcile-main` @ merge de `main` a6ecb468c
- **Tipo**: GOVERNANÇA — reconciliação de topologia por merge, sem mudança de árvore
- **Superfície**: CLI/HTTP; sem UI observável, portanto sem captura de tela

## Escopo

O SWE mergeou a promoção #703 em `main` (a6ecb468c, deploy de produção verde nos runs 48209181709/48209181837). `main` deixou de ser ancestral de `dev` (que avançou com #709/#710). Este roteiro prova que o merge de `main` em `dev` restaura a ancestralidade sem alterar arquivos.

## Passos

1. `git fetch github dev main`; fixar SHAs.
2. `git merge-base --is-ancestor github/main github/dev` → 1 antes do merge.
3. `git diff --stat github/dev..HEAD` → vazio (árvore idêntica).
4. Gates locais: `check_gate_integrity.py` PASS (13 legs/136); `check_deploy_workflows.py` + self-test PASS; `check_ci_path_policy.py` PASS; `check_gate_proof.py --self-test` PASS.
5. Checks obrigatórios no head exato do PR: SUCCESS observados ao vivo.
6. ACR independente; merge com `--merge` (nunca squash — perderia a ancestralidade).
7. Pós-merge: `main` ancestral de `dev` (exit 0). Nenhum agente mergeou `main` nem executou deploy.

## Rollback

Fechar o PR sem mergear; sem mudança de árvore, não há rollback de código.
