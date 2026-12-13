# Evidence — 228 reconciliação main→dev pós-#933 (2026-12-13)

Roadmap: `test-roadmap.md`. Venue: git local no checkout `dev@c6772cc99e`.

| Step | Observed | Result |
|---|---|---|
| 1 árvores | `git diff bcc88dd777 abf7899487` vazio; `main` não-ancestral de `dev` antes do merge | PASS |
| 2 merge | `git merge --no-ff github/main` ort limpo, sem conflitos | PASS |
| 3 pós-merge | `MAIN_ANCESTOR_OK`; `git diff github/dev HEAD` vazio no merge commit | PASS |
| 4 oráculo | `gate-integrity: PASS` (170) no head do PR | PASS |
| 5 CI + ACR | coletados no PR (tríade) | pendente no head |

Lote da próxima promoção (diff `main..dev` pós-reconciliação): fix do SBOM (#934: `release.yml` + bug docs) + docs de status (#935/#227) + docs desta reconciliação — promoção mínima preparando a recriação autorizada da tag `v0.40.0`.

## Errata pós-ACR (2026-12-13, append-only)

O passo 3 ("diff vazio") vale no merge commit `d10b1ff7ac`, antes dos commits de docs desta validação; no head final do PR o diff contra `dev` é exatamente estes 2 arquivos de docs — a igualdade de árvores no merge commit é a prova de neutralidade (reconfirmada pela ACR).
