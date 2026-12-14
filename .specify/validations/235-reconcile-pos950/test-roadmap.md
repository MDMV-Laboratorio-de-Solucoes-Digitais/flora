# Test roadmap 235 — reconciliação main→dev pós-#950

- [ ] Passo 1 (topologia): `merge-base --is-ancestor main dev` FALHA antes (só o merge `be7afdc3e` do #950 está só em main) e OK depois do merge desta branch em dev.
- [ ] Passo 2 (neutralidade): `git diff github/dev...github/main` vazio.
- [ ] Passo 3 (CI): checks obrigatórios verdes no head exato do PR.
- [ ] Passo 4 (ACR): micro-revisão independente do diff.

Rollback: reverter o merge (a promoção do preflight volta a BEHIND).
