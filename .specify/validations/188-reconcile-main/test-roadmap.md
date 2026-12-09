# Roteiro de testes — reconciliação 188 (main → dev)

- **Data**: 2026-12-09 · **Base**: `dev` @ d3b09386e · **Head**: `main` @ 39482300e (merge #721 pelo SWE)
- **Tipo**: GOVERNANÇA — topologia, sem mudança de árvore. Sem UI, sem captura.

## Passos

1. fetch dev/main; `merge-base --is-ancestor main dev` → 1 antes (main avançou com #721).
2. Fast-forward/merge de `main`; `git diff github/dev..HEAD` → vazio.
3. Gates locais: integrity (138), deploy-workflows + self-test, path-policy, gate-proof self-test.
4. Required SUCCESS no head exato do PR (observados ao vivo).
5. ACR independente; merge com `--merge`.
6. Pós-merge: main ancestral de dev (exit 0).
