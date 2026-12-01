# Feature Specification: Guards BOLA dentro da transação tenant (RLS Fase 0b)

**Feature Branch**: `feature/128-rls-tenant-guards`

**Created**: 2026-11-29

**Status**: Implemented (PR #451)

**Input**: Ciclo 128 — Fase 0b do RLS (ADR-0005 fail-closed, ADR-0006 rollout em duas etapas, canário 067): migrar os guards BOLA (`ensure_workspace_in_org_in_tx` e `ensure_user_in_org_in_tx`) para executarem sobre `tenant.executor()` dentro da transação tenant do slice de tarefas, eliminando o último acesso via `state.db_pool` fora do GUC `app.current_organization_id` (achado ACR-P2 do PR #446).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Validação BOLA de workspace e membro dentro da transação tenant (Priority: P1)

Como membro autenticado de uma organização, quero que as verificações de pertencimento de workspace e de membro nas rotas de tarefas executem dentro da mesma `TenantTx` que realiza a leitura e escrita da tarefa, garantindo que todas as consultas SQL da requisição operem sob o GUC `app.current_organization_id` da sessão verificada.

**Why this priority**: fecha o achado ACR-P2 do PR #446 eliminando consultas residuais fora do escopo transacional do GUC no slice de tarefas, sem alterar contratos HTTP, status codes ou DTOs.

**Independent Test**: exercitar os handlers de `flora-api/src/routes/tasks.rs` contra PostgreSQL 18 descartável e verificar que `ensure_workspace_in_org_in_tx` e `ensure_user_in_org_in_tx` utilizam `tenant.executor()` e rejeitam seletores cross-org antes de qualquer mutação.

**Acceptance Scenarios**:

1. **Given** sessão verificada da org A, **When** `POST /api/v1/tasks` ou `GET /api/v1/tasks` valida `workspace_id` ou `assignee_id`, **Then** `ensure_workspace_in_org_in_tx` e `ensure_user_in_org_in_tx` consultam `PgWorkspaceRepository::find_by_id_in_tx` e `PgMembershipRepository::find_by_user_and_organization_in_tx` usando `tenant.executor()`.
2. **Given** `workspace_id` ou `assignee_id` pertencente à org B em requisição autenticada na org A, **When** o handler executa os guards na transação tenant, **Then** a operação falha com erro de validação (422) e a transação executa `rollback()`.
3. **Given** qualquer rota de `flora-api/src/routes/tasks.rs` migrada nos incrementos 127 e 128, **When** o código é inspecionado, **Then** nenhum caminho de consulta de workspace, membership ou tarefa usa `state.db_pool` fora de `begin_tenant`.

---

### User Story 2 - Contratos DB provando rejeição cross-org sob GUC ativo (Priority: P2)

Como mantenedor, quero que os contratos DB do módulo `tasks` comprovem a rejeição de `workspace_id` e `assignee_id` cross-org com `app.current_organization_id` ativo, mantendo os pisos determinísticos do gate intactos.

**Why this priority**: assegura que a mudança interna dos guards BOLA tenha cobertura observável em PostgreSQL 18 real sem enfraquecer o oráculo `check_gate_integrity.py`.

**Independent Test**: executar `cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1` e `python3 scripts/ci/check_gate_integrity.py`.

**Acceptance Scenarios**:

1. **Given** `db_task_cross_org_workspace_rejected` e `db_task_patch_status_and_assignee_tristate`, **When** executados contra PostgreSQL 18 com duas organizações concretas e GUC ativo, **Then** ambos comprovam isolamento cross-org para workspace e atribuição de membro.
2. **Given** os 11 legs configurados em `rust.yml` e `check_gate_integrity.py`, **When** o oráculo do gate é executado, **Then** reporta PASS com `tasks = 7` e `92 total`, sem `skipped` em required checks.

---

### Edge Cases

- `workspace_id` inexistente ou pertencente a outra organização produz o mesmo erro de validação (`workspace not found`), sem vazar existência cross-org.
- `assignee_id` de usuário não membro da organização da sessão é rejeitado antes de criar ou atualizar a tarefa.
- Falha em `reassert()` antes do `commit()` aciona `rollback()` preservando o erro original.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `flora-core/src/repositories/workspace_repository.rs` DEVE expor `PgWorkspaceRepository::find_by_id_in_tx(&mut PgConnection, Uuid)` preservando SQL, bindings e mapeamento de erros de `find_by_id`.
- **FR-002**: `flora-core/src/repositories/membership_repository.rs` DEVE expor `PgMembershipRepository::find_by_user_and_organization_in_tx(&mut PgConnection, Uuid, Uuid)` preservando SQL, bindings e mapeamento de erros de `find_by_user_and_organization`.
- **FR-003**: `flora-api/src/tenant.rs` DEVE expor `ensure_workspace_in_org_in_tx` e `ensure_user_in_org_in_tx` recebendo `&mut PgConnection` e aplicando validação fail-closed idêntica às versões não transacionais.
- **FR-004**: Os handlers de `flora-api/src/routes/tasks.rs` DEVEM invocar exclusivamente os guards `*_in_tx` sobre `tenant.executor()` após `begin_tenant(&state.db_pool, org_id)`.
- **FR-005**: Nenhuma migration, `CREATE POLICY`, `FORCE ROW LEVEL SECURITY`, alteração de role ou mudança em workflows de deploy DEVE ocorrer neste incremento.
- **FR-006**: Os contratos DB `db_task_cross_org_workspace_rejected` e `db_task_patch_status_and_assignee_tristate` DEVEM exercer cenários cross-org concretos sob GUC ativo, preservando `tasks = 7` e `92 total` no gate.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo test --workspace` concluem com exit 0.
- **SC-002**: Todos os 7 contratos `contract::tasks::db::db_*` passam contra PostgreSQL 18 (`7 passed; 0 failed`).
- **SC-003**: `python3 scripts/ci/check_gate_integrity.py` retorna PASS com 11 legs e 92 pisos.
- **SC-004**: Nenhum `state.db_pool` resta fora de `begin_tenant` nos handlers de `tasks.rs`.
