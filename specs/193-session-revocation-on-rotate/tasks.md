# Tasks — 193 revogação de sessões na troca de senha

- [x] T001 Trait+impl `revoke_all_for_user_except_jti`; CAS em `replace_password_hash` (trait+impl)
- [x] T002 Handler: revoga antes do CAS, docstring atualizada
- [x] T003 Contrato `db_password_change_revokes_other_sessions` (HTTP + CAS)
- [x] T004 Piso auth 30→31 lockstep (rust.yml, FLOORS, AGENTS)
- [x] T005 Gates: fmt/clippy workspace + leg auth em PG18 + oráculo
- [ ] T006 PR com tríade (CI head exato + roteiro + ACR) e merge em `dev`
