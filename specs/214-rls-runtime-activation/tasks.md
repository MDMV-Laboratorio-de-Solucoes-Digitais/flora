# Tasks 214 — RLS runtime activation

- [ ] T001 `DatabaseConfig.migration_url` (campo, default, validate) + testes unitários do validate
- [ ] T002 `create_pool_for_url` em `flora-core/src/database.rs`; `create_pool` delega sem mudança de comportamento
- [ ] T003 `main.rs`: trilhas de migração (dedicado/legado/bail) + prontidão (warn legado | probe secdef 7/7 fail-closed)
- [ ] T004 Docs operacionais: cabeçalho de `scripts/db/bootstrap_tenant_roles.sql` + bullet de tenant no `AGENTS.md`
- [ ] T005 Ensaio FR-007 em PG 18 descartável (positivo `flora_app` + negativo fail-closed) → evidência versionada; legs `auth`/`tenant_isolation` no mesmo PG
- [ ] T006 Gates completos (fmt/clippy/workspace/oráculo) + PR com tríade (CI verde no head, evidência, ACR)
