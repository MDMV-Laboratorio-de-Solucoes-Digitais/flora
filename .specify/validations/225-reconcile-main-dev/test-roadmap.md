# Test roadmap — 225 reconciliação main→dev pós-#903

Scope: restauração do invariante "main ancestral de dev" após a promoção #903 (merge-commit `5ae02468` só na `main`), preparando a próxima promoção do lote 220–224. Venue: git local + CI remoto.

| # | Step | Expected | Automatable |
|---|---|---|---|
| 1 | Pré-condição: `git diff 517286d7 5ae02468` vazio | merge sem delta de conteúdo | yes |
| 2 | Merge `--no-ff github/main` em branch da `github/dev` | ort limpo, sem conflitos | yes |
| 3 | Pós-merge: `is-ancestor main HEAD` + diff vs dev vazio no merge commit | ancestralidade restaurada; árvore idêntica | yes |
| 4 | `check_gate_integrity.py` | PASS (170) — mesma árvore verde no merge #931 | yes |
| 5 | CI remoto no head exato + ACR independente | tríade §6 | yes |

Rollback: fechar o PR sem mergear; após merge, nenhuma reversão (nada de conteúdo muda).
