# Evidence — 234 reconciliação main→dev pós-#947 (2026-12-14)

| Step | Observed | Result |
|---|---|---|
| 1 topologia | SWE mergeou #947 às 2026-12-14T16:21:17Z (merge `89a7e2f47366`); contagem main...dev = 1/15; `is-ancestor` falha antes | PASS (diagnóstico) |
| 2 neutralidade | `git diff github/dev...github/main` sem conteúdo (dev contém main via segundo pai do merge #947) | PASS |
| 3 CI | checks obrigatórios no head exato (registrado no PR) | `[NV]` até o run |
| 4 ACR | micro-revisão independente (registrada no PR) | `[NV]` até a rodada |

Fechamento do bug `prod-deploy-queue` (append): em 2026-12-14T16:56Z a raiz de produção passou a responder **302 → /login** — a fila serializada concluiu (API → Web) e a spec 225 ficou efetiva em produção sem nenhum redeploy manual. O item 1 do INBOX à Autonoma (#495) está resolvido por espera; registrado também em comentário no PR dela.
