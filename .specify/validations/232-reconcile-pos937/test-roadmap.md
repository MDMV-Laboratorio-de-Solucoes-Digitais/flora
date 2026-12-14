# Test roadmap 232 — reconciliação main→dev pós-#937

- [ ] Passo 1 (topologia): `git merge-base --is-ancestor github/main github/dev` → esperado FALHA antes (só o merge da promoção #937 está só em main) e OK depois do merge desta branch em dev.
- [ ] Passo 2 (conteúdo neutro): `git diff github/dev...github/main` vazio (nenhum arquivo muda com a reconciliação além desta evidência).
- [ ] Passo 3 (CI): checks obrigatórios verdes no head exato do PR de reconciliação.
- [ ] Passo 4 (ACR): micro-revisão independente do diff (só estes docs + a prova de neutralidade).

Rollback: reverter o merge (dev volta ao estado anterior; promoção #943 volta a BEHIND).
