# Tasks — 191 must_change_password

- [ ] T001 Migration + campo no modelo + coluna em todas as listas do PgUserRepository (+ trait `replace_password_hash`)
- [ ] T002 Flag no provisionamento de membros (rbac.rs)
- [ ] T003 Flag no payload do password login + endpoint `POST /auth/change-password`
- [ ] T004 Contrato DB `db_password_change_clears_must_change_flag` no leg auth
- [ ] T005 Piso auth 29→30 lockstep (rust.yml, FLOORS, AGENTS)
- [ ] T006 Gates: check/test workspace + leg auth em PG18 + clippy/fmt/oráculo
- [ ] T007 PR com tríade (CI head exato + roteiro + ACR) e merge em `dev`
