# Plan — 136: rbac e hitl na transação tenant

1. Adicionar métodos `*_in_tx` em `role_repository.rs`, `membership_repository.rs`, `session_repository.rs` e `user_repository.rs` (`#467`).
2. Migrar `flora-api/src/routes/rbac.rs` e `flora-api/src/routes/hitl.rs` para `TenantTx` (`#468`).
3. Estender `contract::rbac` e `contract::hitl` + executar prova PG18 descartável em `roles`/`memberships` e todos os gates (`#469`).
