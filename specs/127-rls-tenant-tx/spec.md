# Feature Specification: Wrapper de transação tenant (RLS Fase 0)

**Feature Branch**: `feature/127-rls-tenant-tx`

**Created**: 2026-11-29

**Status**: Draft

**Input**: Ciclo 127 — Fase 0 do RLS (ADR-0005 fail-closed, ADR-0006 rollout em duas etapas, canário 067): wrapper `TenantTx` com GUC local, aplicado ao slice de tarefas, com contratos DB e gate determinístico em lockstep.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Operações de tarefa dentro da transação tenant (Priority: P1)

Como membro autenticado de uma organização, quero criar e listar tarefas do workspace da minha organização sabendo que leitura e escrita ocorrem em uma única transação vinculada à minha sessão verificada, sem configuração de sessão e sem depender de uma policy em runtime.

**Why this priority**: é o valor central do incremento — estabelece uma única entrada para transações tenant e fecha o achado P2 da ACR do PR 446 (BOLA) no slice de tarefas, sem exigir promoção de RLS.

**Independent Test**: exercitar os handlers tenant-scoped de `flora-api/src/routes/tasks.rs` contra PostgreSQL 18 descartável com sessão de membro válida; inspecionar que o GUC é a primeira instrução da transação e que nenhum `set_config` existe fora do wrapper.

**Acceptance Scenarios**:

1. **Given** sessão verificada da org A e membro dessa org, **When** `POST /api/v1/tasks` informa workspace da org A, **Then** a tarefa é criada via `TenantTx` com `app.current_organization_id` fixado antes de qualquer outra instrução e reafirmado antes do `COMMIT`.
2. **Given** sessão verificada da org A, **When** `GET /api/v1/tasks` é chamado, **Then** somente tarefas da org A são devolvidas e o filtro `WHERE organization_id = ?` da aplicação permanece ativo.
3. **Given** `workspace_id` ou `assignee_id` de outra organização no corpo da requisição, **When** o handler é chamado, **Then** as guardas `tenant::ensure_workspace_in_org`/`ensure_user_in_org` rejeitam a operação antes da escrita e a transação é revertida.
4. **Given** erro em qualquer etapa após a abertura da transação, **When** o handler termina, **Then** `rollback()` é executado e o erro original é preservado na resposta.

---

### User Story 2 - Isolamento fail-closed observável nos contratos DB (Priority: P2)

Como mantenedor, quero contratos DB que provem que o GUC tenant escopo leitura e escrita, inclusive com GUC ausente ou de outra org, para que uma regressão de isolamento seja detectada automaticamente.

**Why this priority**: torna o isolamento verificável sem ativar RLS em produção; é a pré-condição para a Fase 2 do canário 067.

**Independent Test**: rodar somente os contratos ignorados `contract::tasks::db::db_` em PostgreSQL 18 descartável com as migrations aplicadas, sem tocar em runtime; a mutação da policy no DB descartável deve fazer a asserção cross-org falhar.

**Acceptance Scenarios**:

1. **Given** GUC da org A ativo, **When** um contrato consulta tarefas da org A pelo wrapper, **Then** os IDs da própria org são retornados.
2. **Given** GUC ausente, **When** o contrato consulta IDs existentes, **Then** zero linhas são retornadas (fail-closed, sem fallback permissivo).
3. **Given** GUC da org B, **When** o contrato consulta tarefa da org A, **Then** zero linhas são retornadas e nenhum valor vaza para outra requisição.
4. **Given** policy permissiva temporária `USING (true)` no DB descartável, **When** o cenário cross-org é repetido, **Then** a asserção falha, provando que o teste não é vácuo; após restaurar a policy, o cenário volta a zero linhas.

---

### User Story 3 - Gate determinístico em lockstep com os contratos (Priority: P3)

Como mantenedor, quero que a ampliação dos contratos DB seja refletida nos pisos do gate sem enfraquecer nenhum required check, para que o merge continue exigindo a mesma cobertura.

**Why this priority**: protege a autoridade do gate (ADR-0003) quando novos contratos ignorados entram no leg `tasks`.

**Independent Test**: executar `python3 scripts/ci/check_gate_integrity.py` e conferir que os pisos de `FLOORS` e `run_leg` coincidem, com 11 legs / 92 pisos e nenhum `skipped` em required check.

**Acceptance Scenarios**:

1. **Given** três novos contratos `db_task_*` no leg `tasks`, **When** o oráculo do gate é executado, **Then** o piso `tasks` é 7, o total é 92 e os outros dez legs permanecem com os pisos anteriores.
2. **Given** divergência entre `FLOORS` e `run_leg`, **When** o oráculo é executado, **Then** falha com `gate-integrity: FAIL`, sem condicionar required checks por flag.

---

### Edge Cases

- GUC ausente ou vazio ⇒ `NULL` ⇒ zero linhas; GUC não-vazio e inválido ⇒ erro de cast (`invalid input syntax for type uuid`), fail-closed por erro, não por zero linhas.
- `X-Organization-ID` é seletor não autoritativo: nunca alimenta o GUC; a org vem apenas de `AuthExtractor::require_org()`.
- Sessão sem org, membro de outra org ou `jti` revogado: nenhuma operação tenant é aberta; lookup por `jti` e login precedem o GUC, então `users`/`organizations` ficam fora do canário.
- `reassert()` falhando antes do `COMMIT`: rollback e erro propagado; `commit()`/`rollback()` com erro DB mapeados por `Error::from_sqlx`.
- GUC deve ser local à transação (`set_config(..., true)`): não pode vazar após `commit`/`rollback` nem para outra conexão do pool; proibidos `SET`, `set_config(..., false)` e fallback permissivo.
- Policies, `FORCE`, papéis e credenciais existem somente no DB descartável da prova; rollback exige `NO FORCE` seguido de `DISABLE ROW LEVEL SECURITY` e `DROP POLICY` (§9 do `db-proof-plan.md`).
- Sem dependências novas, sem `unwrap`/`expect`/`panic`/`unsafe`/`#[allow]` e sem migração de schema.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O sistema DEVE expor `flora_core::rls::begin_tenant(pool, org_id)` que abre `BEGIN` explícito e executa `SELECT set_config('app.current_organization_id', $1, true)` como primeira instrução.
- **FR-002**: O valor do GUC DEVE ser derivado apenas de `AuthExtractor::require_org()` (sessão verificada), nunca de header ou de entrada não autenticada; `users`/`organizations` ficam fora do escopo do canário.
- **FR-003**: `TenantTx` DEVE oferecer `executor()` apontando para a mesma transação, `reassert()` antes do `COMMIT`, `commit()` e `rollback()`, com erros mapeados via `flora_core::error::Error::from_sqlx`.
- **FR-004**: Em caso de sucesso DEVE reafirmar o GUC e fazer `COMMIT`; em qualquer erro do handler DEVE fazer `ROLLBACK` preservando o erro original; falha de `reassert()` DEVE acionar rollback.
- **FR-005**: Os handlers tenant-scoped do slice `tasks` (listar, criar, obter, atualizar, excluir) DEVEM executar repositórios SQLx dentro do `TenantTx`, mantendo as guardas BOLA de workspace/assignee e os filtros `WHERE organization_id = ?` intactos.
- **FR-006**: O GUC DEVE ser estritamente local à transação: ausente/vazio resulta em zero linhas, inválido resulta em erro, e nenhum valor pode persistir após `commit`/`rollback` ou vazar entre requisições do pool.
- **FR-007**: Os contratos DB do slice `tasks` DEVEM cobrir, com PostgreSQL 18 descartável: GUC ativo da própria org, GUC ausente e GUC de outra org, além do roundtrip, tri-state de status/assignee e soft-delete já existentes.
- **FR-008**: O piso do leg `tasks` DEVE passar de 4 para 7 em `scripts/ci/check_gate_integrity.py` (`FLOORS`) e `.github/workflows/rust.yml` (`run_leg`) em lockstep, totalizando 11 legs / 92 pisos; os demais dez pisos NÃO DEVEM mudar.
- **FR-009**: Nenhuma policy, `FORCE`, role, credencial, migration, required check ou deploy DEVE ser aplicado em runtime; a prova RLS ocorre somente em DB descartável, com papéis sem `BYPASSRLS`.
- **FR-010**: Este incremento NÃO DEVE alterar a API pública existente além do wrapper em `flora-core`, nem introduzir dependências novas.

### Key Entities *(include if feature involves data)*

- **`begin_tenant` / `TenantTx`**: wrapper de transação SQLx cuja primeira instrução fixa o tenant; expõe executor, reafirmação, `commit` e `rollback`.
- **Sessão autenticada (`AuthExtractor::require_org()`)**: origem autoritativa do `organization_id` verificado; precede qualquer transação tenant.
- **GUC `app.current_organization_id`**: valor UUID local à transação usado pela expressão fail-closed `NULLIF(current_setting(..., true), '')::uuid` na prova descartável.
- **Tarefa e repositório SQLx**: operações do slice `tasks` executadas dentro da transação tenant, com filtros por organização.
- **Contratos DB `db_task_*` e oráculo do gate**: conjunto ignorado do leg `tasks` e os pisos que o protegem.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Os 7 contratos `contract::tasks::db::db_` passam em PostgreSQL 18 descartável, com zero linhas cross-org e zero vazamento de GUC entre requests.
- **SC-002**: `python3 scripts/ci/check_gate_integrity.py` informa `gate-integrity: PASS` com 11 legs / 92 pisos, piso `tasks` = 7, nenhum outro piso alterado e nenhum required check `skipped`.
- **SC-003**: `cargo fmt --all -- --check` e `cargo clippy --workspace --all-targets -- -D warnings` terminam com RC 0, sem novos `unsafe`, `unwrap`, `expect`, `panic` ou `#[allow]`.
- **SC-004**: A mutação com policy permissiva no DB descartável faz a asserção cross-org falhar; após restaurar a policy e aplicar `NO FORCE` + `DISABLE ROW LEVEL SECURITY` + `DROP POLICY`, as contagens voltam ao baseline registrado no `db-proof-plan.md` §9.
- **SC-005**: Auditoria do código mostra uma única entrada de transação tenant (`begin_tenant`) e nenhum `set_config` fora dela, com as guardas de `flora-api/src/tenant.rs` preservadas.
- **SC-006**: Nenhuma mudança em runtime, credenciais, deploy, configuração de branch, migrations ou frontend; CI remoto e ACR permanecem `[NV]` até execução pelo orquestrador.

## Assumptions

- PostgreSQL 18 descartável em porta livre, com as migrations de `flora-core/src/migrations/sql/` aplicadas e sem dado de produção; `FLORA_DATABASE__POSTGRES_URL` e `DATABASE_URL` apontam para o mesmo DB (sem registrar valores secretos).
- O filtro `WHERE organization_id = ?` da aplicação continua sendo a fronteira primária de isolamento; o wrapper é inofensivo sem policies e não autoriza promoção de RLS (ADR-0006 §3).
- Reaproveitam-se `AppState::db_pool`, `flora_core::error::{Error, Result}`, SQLx e Uuid já presentes; o projeto permanece edit-only neste ciclo, com gates executados pelo orquestrador.
- SemVer, changelog e procedimento de rollback deste incremento DEVEM ser registrados em `specs/127-rls-tenant-tx/release.md`, não neste spec.
- Resultados não observados permanecem `PENDENTE`/`[NV]` em `evidence.md`; este documento define critérios, não registra execução.
