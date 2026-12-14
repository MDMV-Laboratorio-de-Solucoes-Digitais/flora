# Test roadmap 242 — reconciliação main→dev pós-#962

1. `merge-base --is-ancestor main dev` falha antes (só o merge `3f1569b361d3` do #962 está só em main) e passa após o merge.
2. `git diff github/dev...github/main` vazio.
3. Checks obrigatórios verdes no head exato do PR (agora via agregadores).
4. Micro-ACR do diff (só estes docs).

Rollback: reverter o merge.
