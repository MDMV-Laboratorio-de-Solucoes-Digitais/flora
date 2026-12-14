# Test roadmap 238 — reconciliação main→dev pós-#956

1. `merge-base --is-ancestor main dev` falha antes (só o merge `dfa87960e` do #953+auditoria está em main) e passa após o merge.
2. `git diff github/dev...github/main` vazio.
3. Checks obrigatórios verdes no head exato do PR.
4. Micro-ACR do diff (só estes docs).

Rollback: reverter o merge.
