# Evidência — reconciliação 184

- **Data/hora**: 2026-12-09T04:2xZ
- **Head local**: `c145b349e` (merge de `main` a6ecb468c em `dev` 8cef95cb5)
- `[EV]` comando executado + saída observada; `[NV]` remoto não observado.

| Passo | Comando | Saída | Resultado |
|---|---|---|---|
| 1 | `git fetch github dev main --prune` | refs atualizadas (dev 8cef95cb5, main a6ecb468c) | PASS `[EV]` |
| 2 | `git merge-base --is-ancestor github/main github/dev` | exit 1 antes do merge | PASS `[EV]` |
| 3 | `git diff --stat github/dev..HEAD` | vazio (merge limpo ort, árvore idêntica) | PASS `[EV]` |
| 4 | gates locais | a preencher no head do PR | pendente |
| 5 | checks no head exato | a preencher | pendente |
| 6 | ACR + merge `--merge` | a preencher | pendente |
| 7 | ancestralidade pós-merge | a preencher | pendente |
