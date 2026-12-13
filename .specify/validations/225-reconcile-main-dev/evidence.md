# Evidence — 225 reconciliação main→dev pós-#903 (2026-12-13)

Roadmap: `test-roadmap.md`. Venue: git local no checkout `dev@73078018a6`.

| Step | Observed | Result |
|---|---|---|
| 1 árvores | `git diff 517286d764 5ae02468a3` vazio (TREES_EQUAL_OK); `main` não-ancestral de `dev` antes do merge | PASS |
| 2 merge | `git merge --no-ff github/main` ort limpo, sem conflitos | PASS |
| 3 pós-merge | `MAIN_ANCESTOR_OK`; `git diff github/dev HEAD` vazio no merge commit | PASS |
| 4 oráculo | `gate-integrity: PASS` (170) no head do PR | PASS |
| 5 CI + ACR | coletados no PR (tríade) | pendente no head |

Lote que a próxima promoção levará (diff `main..dev`, 95 arquivos): spec 220 (remoção pool-direct), 221 (bootstrap secdef + migration + probe 14), docs de status 222 (#916), 222 purge, 223 WS resync, 224 hub multi-nó.
