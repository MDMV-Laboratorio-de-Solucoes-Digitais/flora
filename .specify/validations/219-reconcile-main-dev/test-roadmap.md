# Test roadmap — 219 reconciliação main→dev (topologia)

Scope: restauração do invariante "main ancestral de dev" após a promoção #886 (merge-commit `40f227de` só existe na `main`). Venue: git local + CI remoto no head do PR.

| # | Step | Expected | Automatable |
|---|---|---|---|
| 1 | Pré-condição: `git diff 85f47b0 40f227de` vazio (árvores iguais) | merge sem delta de conteúdo | yes |
| 2 | Merge `--no-ff github/main` em branch a partir de `github/dev` | sem conflitos; resultado ort limpo | yes |
| 3 | Pós-merge (no merge commit, antes dos docs): `merge-base --is-ancestor github/main HEAD` e `git diff github/dev HEAD` vazios | ancestralidade restaurada; árvore idêntica à dev pré-merge | yes |
| 4 | `check_gate_integrity.py` na árvore mergeada | PASS (170 pisos) — mesma árvore já verde no merge #901 | yes |
| 5 | CI remoto no head exato do PR + ACR independente | tríade do §6 | yes |

Rollback: fechar o PR sem mergear (nada pousa em `dev`); se já mergeado, nenhuma reversão é necessária — o merge não altera conteúdo, apenas restaura a ancestralidade.
