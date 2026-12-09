# Plan — 186

1. `flora-core/src/models/role.rs`: `Permission::ALL` + `pub mod policy` com as fatias nomeadas (ordem idêntica às atuais).
2. Rotas (channels/dms/files/tasks/notes/websocket/rbac): remover consts locais, importar de `flora_core::models::role::policy` (aliases onde o nome local difere).
3. Frontend: board passa `onAssigneeChange` só com assign/admin (tasks page deriva canAssign).
4. Gates: fmt/clippy, suíte DB completa (13 módulos) em PG18 descartável, frontend check/lint/Vitest/build, oracle 138 inalterado.
