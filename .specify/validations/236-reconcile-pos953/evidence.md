# Evidence — 236 reconciliação main→dev pós-#953 (2026-12-14)

| Step | Observed | Result |
|---|---|---|
| 1 topologia | SWE mergeou #953 às 18:42:41Z (merge `401bc4c88da4`); `rev-list --left-right --count main...dev` = 1/4 (o 4 são docs/auditoria #954 em dev); `is-ancestor` falha antes | PASS (diagnóstico) |
| 2 neutralidade | `git diff github/dev...github/main` vazio — o merge #953 já contém todo o conteúdo de main em dev pelo segundo pai | PASS |
| 3 CI | contexts obrigatórios no head exato do PR (registrado no PR) | `[NV]` até o run |
| 4 ACR | micro-revisão independente (registrada no PR) | `[NV]` até a rodada |

Após o merge, `main` volta a ser ancestral de `dev`, destravando a promoção da auditoria de estado (#954) ao SWE.
