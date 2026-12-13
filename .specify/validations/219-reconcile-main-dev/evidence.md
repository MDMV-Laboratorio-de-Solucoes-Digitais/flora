# Evidence — 219 reconciliação main→dev (2026-12-13)

Roadmap: `test-roadmap.md`. Venue: git local no checkout `dev@c0f1974de5`.

| Step | Observed | Result |
|---|---|---|
| 1 árvores pré-merge | `git diff --stat 85f47b0671 40f227de28` vazio; parents de `40f227de28`: `4730f5ac3f 85f47b0671`; merge-base(main,dev) = `85f47b0671`; `is-ancestor main dev` = falso | PASS (causa raiz confirmada) |
| 2 merge | `git merge --no-ff github/main` → "Merge made by the 'ort' strategy", sem conflitos; commit `442935a05a` | PASS |
| 3 pós-merge | `MAIN_ANCESTOR_OK`; `git diff --stat github/dev HEAD` vazio (árvore idêntica à dev) | PASS |
| 4 oráculo | registrado no PR (mesma árvore verde no merge #901) | ver § gate no corpo do PR |
| 5 CI + ACR | coletados no PR (tríade) | pendente no head |

Conteúdo que a próxima promoção levará (diff `main..dev` pré-reconciliação, 36 arquivos): spec 217-load (workflow + harness docs), spec 218 release-prep (workflow + cog.toml + SDD) e bump `0.40.0` (Cargo.toml/lock) — exatamente os merges #894/#895/#901 já validados em `dev`.

## Errata pós-ACR (2026-12-13, append-only)

O passo 3 ("diff vazio") vale em `442935a05a`, antes dos commits de docs desta validação; no head final do PR o diff contra `dev` é exatamente estes 2 arquivos de docs (26 inserções) — a igualdade de árvores no merge commit é a prova de neutralidade de conteúdo (reconfirmada pela ACR: tree `442935a05a` = tree `c0f1974de5`). O passo 4 (oráculo) executou PASS na árvore mergeada (15 legs/170), reproduzido também pela ACR.
