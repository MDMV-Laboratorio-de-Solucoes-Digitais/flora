# Test roadmap 233 — reconciliação main→dev pós-#943

- [ ] Passo 1 (topologia): `git merge-base --is-ancestor github/main github/dev` → FALHA antes (só o merge da promoção #943, `0ce82324`, está só em main) e OK depois do merge desta branch em dev.
- [ ] Passo 2 (conteúdo neutro): `git diff github/dev...github/main` vazio (a reconciliação não muda nenhum arquivo além desta evidência).
- [ ] Passo 3 (CI): checks obrigatórios verdes no head exato do PR de reconciliação.
- [ ] Passo 4 (ACR): micro-revisão independente do diff (só estes docs + neutralidade).

Rollback: reverter o merge (dev volta ao estado anterior; a promoção do fix #945 volta a BEHIND).
