# Spec — 136: rbac e hitl na transação tenant (RLS Fase 0h)

## Requisitos Funcionais
- **FR-001**: `PgRoleRepository` expõe `find_by_organization_id_in_tx`, `find_by_name_and_organization_in_tx`, `create_in_tx`, `update_in_tx`, `delete_in_tx`.
- **FR-002**: `PgMembershipRepository` expõe `find_by_organization_id_in_tx`, `create_in_tx`, `update_role_in_tx`, `delete_in_tx`.
- **FR-003**: `PgSessionRepository` expõe `revoke_for_user_and_organization_in_tx`.
- **FR-004**: `PgUserRepository` expõe `find_by_id_in_tx`, `find_by_ids_in_tx`, `find_by_email_in_tx`, `create_in_tx`.
- **FR-005**: Todos os 9 handlers de `flora-api/src/routes/rbac.rs` executam guarda de permissão e queries em uma única `TenantTx` via `begin_tenant` + `finish_tenant_tx`, com Argon2id computado antes da transação em `add_member`.
- **FR-006**: `require_hitl_operator` em `flora-api/src/routes/hitl.rs` executa em `TenantTx` e libera a transação antes de `hitl_receipt_adapter().emit(...)`.
- **FR-007**: `contract::rbac` (6 testes) e `contract::hitl` (3 testes) validam `assert_tenant_guc_bound_and_not_leaked`.
