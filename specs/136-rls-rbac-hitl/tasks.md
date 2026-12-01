# Tasks — 136: rbac e hitl na transação tenant

- **T-001** (`#467`): Métodos `*_in_tx` em `PgRoleRepository`, `PgMembershipRepository`, `PgSessionRepository`, `PgUserRepository`.
- **T-002** (`#468`): Migração dos 9 handlers de `rbac.rs` e de `require_hitl_operator` em `hitl.rs` para `TenantTx`.
- **T-003** (`#469`): Contratos `contract::rbac` (6/6), `contract::hitl` (3/3), prova RLS + mutação em PG18 descartável e SDD R4/R7 (`0.21.0 -> 0.22.0`).
