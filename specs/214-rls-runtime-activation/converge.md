# Converge 214 — RLS runtime activation (append-only)

- Spec/plan/tasks/analyze convergidos com dois adendos nascidos do ensaio executado (detalhe na evidence): (1) FR-008/009 — escritas de sessão (`create` em TenantTx na org da sessão com nil incluso; `revoke`/`revoke_all_for_user_except_jti` via funções secdef) porque o password-login violava a policy de `sessions` sob FORCE; (2) FR-010 — password-change via secdef (lookup por id + CAS de hash) e `revoke_by_jti` composto, porque o handler lia `users` pelo pool direto (zero linhas sem GUC).
- Comportamento preservado declarado: sem `FLORA_DATABASE__MIGRATION_URL`, o startup é idêntico ao anterior (migrações pelo pool da app, bypass obrigatório, suíte completa verde). O flip operacional em staging/produção **não** foi executado: continua ato do SWE (B2) com o procedimento no cabeçalho do bootstrap.
- Leituras pool-diretas residuais fora dos fluxos ensaiados (ex.: nome de autor no WS via `find_by_id`) degradam para fallback e não quebram auth; inventário completo pré-flip é trabalho futuro próprio.
- Pendente nesta data: CI remoto no head exato e ACR independente (tríade do PR).
