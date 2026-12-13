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
