# Tasks 221 — bootstrap FORCE-safe via SECURITY DEFINER

- [x] T001 Migration 20261213000002: 3 funções secdef + REVOKEs + bloco guarded (ownership, EXECUTE, INSERT grants)
- [x] T002 Handler bootstrap + status via secdef; remover insert_tenant/insert_session
- [x] T003 Startup: apply_startup_password via replace incondicional secdef
- [x] T004 Probe 11→14 (main.rs) + bootstrap_tenant_roles.sql (3 nomes + INSERT grants)
- [x] T005 Provas: fmt/clippy/test + leg bootstrap 13/13 PG18 + ensaio flora_app sem GUC + oráculo
- [ ] T006 PR com tríade (CI verde no head exato, evidência, ACR)
