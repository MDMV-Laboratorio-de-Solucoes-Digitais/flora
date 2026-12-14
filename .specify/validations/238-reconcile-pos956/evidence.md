# Evidence — 238 reconciliação main→dev pós-#956 (2026-12-14)

| Step | Observed | Result |
|---|---|---|
| 1 topologia | SWE mergeou #956 às 19:20:26Z (merge `dfa87960eace`); `rev-list --left-right --count main...dev` = 1/6 | PASS (diagnóstico) |
| 2 neutralidade | `git diff github/dev...github/main` sem conteúdo | PASS |
| 3 CI | contexts obrigatórios no head exato (registrado no PR) | `[NV]` até o run |
| 4 ACR | micro-revisão independente (registrada no PR) | `[NV]` até a rodada |

Após o merge, `main` volta a ser ancestral de `dev`, destravando a promoção da janela operacional (#957, já em dev).
