# Test roadmap 236 — reconciliação main→dev pós-#953

- [ ] Passo 1: `merge-base --is-ancestor main dev` falha antes (só o merge `401bc4c88` da promoção #953 está só em main) e passa após o merge desta branch em dev.
- [ ] Passo 2: `git diff github/dev...github/main` vazio.
- [ ] Passo 3: checks obrigatórios verdes no head exato do PR.
- [ ] Passo 4: micro-ACR do diff (só estes docs).

Rollback: reverter o merge.
