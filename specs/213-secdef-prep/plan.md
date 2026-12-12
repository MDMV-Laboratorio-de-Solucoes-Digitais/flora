# Plan 213 — SECURITY DEFINER prep

Base `github/dev@98f642b56b`.

1. Migration `20261212000001_security_definer_pretenant_lookups.sql`: 7 funções + `REVOKE ALL FROM PUBLIC` + bloco `DO` guardado (cria `flora_secdef` se ausente; `ALTER FUNCTION ... OWNER TO flora_secdef`; `GRANT EXECUTE ... TO flora_app` se existir) com `EXCEPTION WHEN insufficient_privilege THEN RAISE NOTICE` para nunca derrubar o deploy; cabeçalho documenta a ordenação migration↔bootstrap.
2. `scripts/db/bootstrap_tenant_roles.sql`: seção guardada pós-grants (garante role, transfere ownership das 7 funções via `pg_proc`, concede EXECUTE a `flora_app`).
3. Repositories: SQL de `find_by_jti` (session), `find_by_oidc_subject`/`find_by_email` (user, sem hash), `find_by_user_and_organization`/`find_by_user_id` (membership), `find_by_idp_org_id` (organization) → `SELECT ... FROM flora_lookup_*(...)`; novo método `find_for_password_auth_by_email` na trait `UserRepository` + impl PG (função full-row); ajustar mocks/impls afetados conforme o compilador indicar.
4. `flora-api/src/routes/auth.rs`: password-login passa a usar o método novo (único call site).
5. Contrato `db_secdef_lookups_without_guc` em `tenant_isolation.rs` (piso 9→10 em `rust.yml` + `FLOORS`): seeds via pool superuser; role de contrato existente (`flora_rls_contract_app`) + `GRANT EXECUTE` idempotente no setup; tx com `SET LOCAL ROLE` sem GUC — controles negativos (SELECT direto = 0), chamadas às funções (linhas presentes, hash NULL nas sem-segredo / presente na de password-auth, chaves erradas vazias), owner conferido via catálogo; camada repo via pool de 1 conexão com `SET ROLE` (precedente `:460-491`).
6. Gates: fmt/clippy/workspace test, legs `tenant_isolation` + `auth` em PG18 fresco, oráculo (167), frontend intacto (check/unit só por completude se tocar algo — não toca).
