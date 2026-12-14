# Evidence — 233 reconciliação main→dev pós-#943 (2026-12-14)

| Step | Observed | Result |
|---|---|---|
| 1 topologia | SWE mergeou a promoção #943 em 2026-12-14T15:30:16Z (merge `0ce82324148f`); `rev-list --left-right --count main...dev` = 1/8 — o único commit só em main é esse merge; `merge-base --is-ancestor main dev` falha antes | PASS (diagnóstico) |
| 2 neutralidade | `git diff github/dev...github/main` vazio — dev já contém todo o conteúdo de main via o segundo pai do merge #943 | PASS |
| 3 CI | checks obrigatórios no head exato do PR de reconciliação (registrado no PR) | `[NV]` até o run |
| 4 ACR | micro-revisão independente (registrada no PR) | `[NV]` até a rodada |

Nota: padrão das reconciliações pós-promoção (#902/#932/#936/#944). Após o merge, `main` volta a ser ancestral de `dev` e abre-se a promoção do fix do harness (#945, já em dev) para o SWE.

Deploy da 225 em produção: sondas repetidas a `https://flora.mdmv.qzz.io/` ainda retornavam 200 (landing) minutos após o merge em main — deploy via webhook/Git-source em curso ou atrasado `[NV]`; o redirect 302 é o sinal de conclusão a observar.
