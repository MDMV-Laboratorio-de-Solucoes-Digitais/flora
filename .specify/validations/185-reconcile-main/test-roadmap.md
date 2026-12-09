# Roteiro de testes — reconciliação 185 (main → dev)

- **Data**: 2026-12-09
- **Base**: `dev` @ d6826aeed · **Head**: `chore/185-reconcile-main` @ merge de `main` add934ce0
- **Tipo**: GOVERNANÇA — reconciliação de topologia por merge, sem mudança de árvore
- **Superfície**: CLI/HTTP; sem UI, sem captura.

## Passos

1. `git fetch github dev main`; `merge-base --is-ancestor main dev` → 1 antes.
2. Merge de `main` em `dev`; `git diff github/dev..HEAD` → vazio.
3. Gates locais: integrity (136→137 após o #713 já estar em dev; piso dms 24), deploy-workflows + self-test, path-policy, gate-proof self-test.
4. Required SUCCESS no head exato do PR (observados ao vivo antes do merge).
5. ACR independente; merge com `--merge` (nunca squash).
6. Pós-merge: `main` ancestral de `dev` (exit 0). Nenhum agente mergeou `main`/deployou.

## Rollback

Fechar o PR sem mergear; sem mudança de árvore, sem rollback de código.
