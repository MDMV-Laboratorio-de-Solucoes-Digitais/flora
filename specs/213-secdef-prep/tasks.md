# Tasks 213 — SECURITY DEFINER prep

- [x] T001 migration `20261212000001` (7 funções + guardas de role/grant)
- [x] T002 repositories: rewiring pool (session/user×3/membership×2/org) + trait `find_for_password_auth_by_email` + call site do password-login
- [x] T003 `scripts/db/bootstrap_tenant_roles.sql`: seção autoritativa (role/owner/grants)
- [x] T004 contrato `db_secdef_lookups_without_guc` + piso `tenant_isolation` 9→10 (`rust.yml`, `FLOORS`)
- [x] T005 gates (fmt/clippy/workspace + legs auth/tenant_isolation PG18 + oráculo) e evidência
- [ ] T006 PR com tríade (CI verde no head, evidência, ACR)
