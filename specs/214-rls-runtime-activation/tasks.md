# Tasks 214 — RLS runtime activation

- [x] T001 `DatabaseConfig.migration_url` (campo, default, validate) + testes unitários do validate
- [x] T002 `create_pool_for_url` em `flora-core/src/database.rs`; `create_pool` delega sem mudança de comportamento
- [x] T003 `main.rs`: trilhas de migração (dedicado/legado/bail) + prontidão (warn legado | probe secdef 7/7 fail-closed)
- [x] T004 Docs operacionais: cabeçalho de `scripts/db/bootstrap_tenant_roles.sql` + bullet de tenant no `AGENTS.md`
- [x] T005 Ensaio FR-007 em PG 18 descartável (positivo `flora_app` + negativo fail-closed) → evidência versionada; legs `auth`/`tenant_isolation` no mesmo PG
- [ ] T006 Gates completos (fmt/clippy/workspace/oráculo) + PR com tríade (CI verde no head, evidência, ACR)
- [x] T007 Adendo FR-008: migration das 2 funções de revogação + `create()` em TenantTx + `revoke`/`revoke_all_for_user_except_jti` via secdef + bootstrap (nomes/grants)
- [x] T008 Adendo FR-009: probe 7→9 no startup + contrato `db_secdef_session_writes_without_guc` (piso 10→11) + reensaio com refresh
- [x] T009 Adendo FR-010: funções definer de password-change (lookup por id + CAS) na migration/bootstrap + trait/repo/handler + `revoke_by_jti` composto + probe 9→11 + asserções no contrato
