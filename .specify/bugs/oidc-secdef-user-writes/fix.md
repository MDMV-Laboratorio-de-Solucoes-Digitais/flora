# Fix — escritas de usuário OIDC via SECURITY DEFINER (2026-12-16)

## Mudanças

- Nova migration `20261214000001_security_definer_oidc_user_writes.sql`
  (padrão de 20261213000001): `flora_bind_oidc_subject` (CAS) e
  `flora_insert_user` (INSERT…RETURNING), `SECURITY DEFINER`,
  `REVOKE ALL FROM PUBLIC`, bloco DO com transferência de ownership
  para `flora_secdef` + `GRANT EXECUTE` a `flora_app` quando as roles
  existem (defere ao bootstrap script com WARNING, como os anteriores).
- `PgUserRepository::create` e `set_oidc_subject_if_absent` passam a
  chamar as funções; comentários registram o porquê (FORCE RLS sem GUC).
- Probe de prontidão (`flora-api/src/main.rs`): 14 → 16 funções
  exigidas (`ready == 16`, doc/lista/mensagem atualizados).
- `scripts/db/bootstrap_tenant_roles.sql`: as 2 funções entram na lista
  de ownership/grant (o `GRANT INSERT … TO flora_secdef` já existia).
- Contrato novo `db_secdef_oidc_user_writes_without_guc` em
  `tenant_isolation.rs` + grants no helper existente; floors
  `tenant_isolation` 11 → 12 em `rust.yml` e no oráculo (total 171).

## Fora de escopo

- `create_in_tx` e demais escritas tenant-scoped (já cobertas pelo GUC).
- Sessão: criação já passa por TenantTx (spec 214, sem definer).
