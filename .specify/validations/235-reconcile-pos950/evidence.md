# Evidence — 235 reconciliação main→dev pós-#950 (2026-12-14)

| Step | Observed | Result |
|---|---|---|
| 1 topologia | SWE mergeou #950 às 2026-12-14T17:32:51Z (merge `be7afdc3eed6`); contagem main...dev = 1/11; `is-ancestor` falha antes | PASS (diagnóstico) |
| 2 neutralidade | `git diff github/dev...github/main` sem conteúdo (dev contém main via segundo pai do merge #950) | PASS |
| 3 CI | checks obrigatórios no head exato (registrado no PR) | `[NV]` até o run |
| 4 ACR | micro-revisão independente (registrada no PR) | `[NV]` até a rodada |

Padrão das reconciliações pós-promoção (#944/#946/#949). Após o merge, abre-se a promoção do preflight de token (#951, já em dev) para o SWE.
