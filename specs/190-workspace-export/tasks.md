# Tasks — 190 workspace export

- [x] T001 Handler `export_workspace` + DTOs em `flora-api/src/routes/workspace.rs` (TenantTx, guards, loops de completude, attachment JSON)
- [x] T002 Rota `GET /{workspace_id}/export` em `create_workspace_router()`
- [x] T003 Contrato DB no leg `workspace`: membro exporta conteúdo completo (task/nota/mensagem/arquivo) — `db_workspace_export_full_content_for_member`
- [x] T004 Contrato DB: não-membro → 403 e cross-org → 422 (`db_workspace_export_denied_for_non_member_and_cross_org`)
- [x] T005 Bump lockstep do piso `workspace` 3→5 (`rust.yml`, `FLOORS`, AGENTS)
- [x] T006 Gates locais: fmt/clippy/oráculo + legs `workspace` e `auth` verdes em PG18
- [ ] T007 PR com tríade (CI head exato + roteiro + ACR) e merge em `dev`
