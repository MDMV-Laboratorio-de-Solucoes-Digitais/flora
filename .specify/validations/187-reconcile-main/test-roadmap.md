# Roteiro de testes — reconciliação 187 (main → dev)

- **Data**: 2026-12-09 · **Base**: `dev` @ 447671517 · **Head**: merge de `main` 0ea047dc8
- **Tipo**: GOVERNANÇA — topologia por merge, sem mudança de árvore. Sem UI, sem captura.

## Passos

1. fetch dev/main; `merge-base --is-ancestor main dev` → 1 antes.
2. Merge de `main`; `git diff github/dev..HEAD` → vazio.
3. Gates locais: integrity (138), deploy-workflows + self-test, path-policy, gate-proof self-test.
4. Required SUCCESS no head exato do PR (observados ao vivo).
5. ACR independente; merge com `--merge`.
6. Pós-merge: main ancestral de dev (exit 0).
