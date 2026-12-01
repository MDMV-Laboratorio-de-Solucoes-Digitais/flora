# Spec — 138: Fechamento Fase 0 RLS (`org`, `websocket`, `select_organization`)

## Requisitos Funcionais
- **FR-001 (`#474`)**: `PgOrganizationRepository` expõe `find_by_id_in_tx` e `create_in_tx`.
- **FR-002 (`#474`)**: `org.rs` (`create_org` atômico, `get_org` e enriquecimento por org em `list_user_orgs`) executa sob `TenantTx` (`begin_tenant` + `finish_tenant_tx`).
- **FR-003 (`#474`)**: `websocket.rs` (`validate_channel_ownership` e persistência em `handle_send_message`) executa em `TenantTx` mantendo Valkey e lookup de autor (`users`) fora da transação.
- **FR-004 (`#474`)**: `auth.rs::select_organization` valida membership e cria nova sessão org-scoped sob `begin_tenant(&state.db_pool, req.organization_id)` antes/junto à revogação da sessão `Uuid::nil()`.
- **FR-005 (`#475`)**: `contract::websocket` (9/9) e `contract::auth` (25/25) verificam `assert_tenant_guc_bound_and_not_leaked`; prova PG18 cobre as 9 tabelas tenant diretas + `organizations`.
