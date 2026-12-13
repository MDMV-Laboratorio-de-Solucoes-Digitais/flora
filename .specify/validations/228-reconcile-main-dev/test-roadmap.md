# Test roadmap — 228 reconciliação main→dev pós-#933

Scope: restaurar "main ancestral de dev" após a promoção #933 (merge-commit `abf78994` só na `main`), habilitando a promoção mínima do fix do SBOM (#934) + docs (#935). Venue: git local + CI remoto.

| # | Step | Expected | Automatable |
|---|---|---|---|
| 1 | Pré-condição: diff `bcc88dd777..abf7899487` vazio | merge sem delta de conteúdo | yes |
| 2 | Merge `--no-ff github/main` em branch da `github/dev` | ort limpo | yes |
| 3 | Pós-merge: `is-ancestor main HEAD` + diff vs dev vazio no merge commit | ancestralidade restaurada; árvore idêntica | yes |
| 4 | `check_gate_integrity.py` | PASS (170) — mesma árvore verde nos merges #934/#935 | yes |
| 5 | CI remoto no head exato + ACR independente | tríade §6 | yes |

Rollback: fechar o PR sem mergear; após mergear, nada a reverter (sem delta de conteúdo).
