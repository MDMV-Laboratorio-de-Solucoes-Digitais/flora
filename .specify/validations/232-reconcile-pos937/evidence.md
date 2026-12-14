# Evidence — 232 reconciliação main→dev pós-#937 (2026-12-14)

| Step | Observed | Result |
|---|---|---|
| 1 topologia | `git rev-list --left-right --count dev...main` = 57/1; o único commit só em main é `1a9ec91b65` (merge da promoção #937); `merge-base --is-ancestor main dev` falha antes do merge | PASS (diagnóstico) |
| 2 neutralidade | `git diff --stat github/dev...github/main` vazio — dev já contém todo o conteúdo de main via o segundo pai do merge #937 | PASS |
| 3 CI | checks obrigatórios no head exato do PR de reconciliação (registrado no PR) | `[NV]` até o run |
| 4 ACR | micro-revisão independente (registrada no PR) | `[NV]` até a rodada |

Nota: este é o padrão já exercitado nas reconciliações pós-promoção (#902/#932/#936). Após o merge, `main` volta a ser ancestral de `dev` e a promoção da 225 (#943) destrava.
