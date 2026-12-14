# Test roadmap 240 — reconciliação main→dev pós-#959

1. `merge-base --is-ancestor main dev` falha antes (só o merge `f69325656a1c` do #959 está em main) e passa após o merge.
2. `git diff github/dev...github/main` vazio.
3. Checks obrigatórios verdes no head exato do PR.
4. Micro-ACR do diff (só estes docs).

Rollback: reverter o merge.
