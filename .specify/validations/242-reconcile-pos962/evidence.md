# Evidence — 242 reconciliação main→dev pós-#962 (2026-12-14)

| Step | Observed | Result |
|---|---|---|
| 1 topologia | SWE mergeou #962 às 22:50:38Z (merge `3f1569b361d3`); contagem main...dev = 1/4 | PASS (diagnóstico) |
| 2 neutralidade | `git diff github/dev...github/main` sem conteúdo | PASS |
| 3 CI | contexts obrigatórios no head exato (registrado no PR) | `[NV]` até o run |
| 4 ACR | micro-revisão independente (registrada no PR) | `[NV]` até a rodada |

Após o merge, `main` volta a ser ancestral de `dev`, destravando a promoção do registro da janela B3 (#965, já em dev).
