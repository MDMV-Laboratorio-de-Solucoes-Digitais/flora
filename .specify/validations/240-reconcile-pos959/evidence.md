# Evidence — 240 reconciliação main→dev pós-#959 (2026-12-14)

| Step | Observed | Result |
|---|---|---|
| 1 topologia | SWE mergeou #959 às 20:19:10Z (merge `f69325656a1c`); contagem main...dev = 1/4 | PASS (diagnóstico) |
| 2 neutralidade | `git diff github/dev...github/main` sem conteúdo | PASS |
| 3 CI | contexts obrigatórios no head exato (registrado no PR) | `[NV]` até o run |
| 4 ACR | micro-revisão independente (registrada no PR) | `[NV]` até a rodada |

Após o merge, `main` volta a ser ancestral de `dev`, destravando a promoção do registro do flip (#960, já em dev).
