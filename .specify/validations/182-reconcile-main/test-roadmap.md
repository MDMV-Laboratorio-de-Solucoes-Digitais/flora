# Roteiro de testes — reconciliação 182 (main → dev)

- **Data**: 2026-12-08
- **Base**: `github/dev` @ b5fc0c0d7 · **Head**: `chore/182-reconcile-main` (merge de `github/main` 492d09f30)
- **Tipo**: GOVERNANÇA — reconciliação de topologia por merge, árvore idêntica
- **Superfície**: CLI/HTTP; sem UI observável

## Passos

1. `git fetch --all --prune`; `git merge-base --is-ancestor github/main github/dev` → 1 antes.
2. `git diff --stat github/dev..HEAD` → vazio.
3. Gates locais: `check_gate_integrity.py` (13 legs / 132), `check_deploy_workflows.py`, `--self-test`, `check_gate_proof.py --self-test`, `check_ci_path_policy.py`.
4. Checks required no head exato do PR: `frontend-build`, `rust-build`, `db-tests`, `dependency-review`.
5. ACR independente; recheque imediato; `gh pr merge --merge`.
6. Pós-merge: `git fetch --all`, `git merge-base --is-ancestor github/main github/dev` → 0.
7. Nenhum agente mescla `main` nem executa deploy.

## Rollback

Fechar o PR sem mesclar; sem mudança de árvore, não há rollback de código.
