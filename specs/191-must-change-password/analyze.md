# Analyze — 191 must_change_password (gate pré-implementação)

**PASS — sem conflitos.** Consistência spec→plan→tasks verificada contra o código em 2026-12-11:

- Provisionamento único nomeado (`provision_new_member_user_in_tx`) é o único caminho que cria usuário local com senha conhecida por terceiro — marcação do flag cabe exatamente ali.
- `PasswordService::validate_password` já devolve `Error::Validation` (422) com field — FR-005 reusável sem código novo de policy.
- `verify_or_dummy` preserva o anti-oracle do login para o endpoint de troca.
- Listas de colunas do `PgUserRepository` enumeradas por inspeção (9 SELECT/RETURNING + 2 INSERT) — todas ganham a coluna; literais `User{}` quebram em compile-time e serão corrigidos na passada.
- R1 satisfeito: `decision.md` com `Veredito: go`.
