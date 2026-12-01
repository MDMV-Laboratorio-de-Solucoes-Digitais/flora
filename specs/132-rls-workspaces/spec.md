# Feature Specification: Workspaces na transação tenant (RLS Fase 0e)

**Feature Branch**: `feature/132-rls-workspaces`

**Created**: 2026-11-30

**Status**: Draft

**Input**: Ciclo 132 — Fase 0e do RLS (ADR-0005 fail-closed, ADR-0006 rollout em duas etapas): aplicar o wrapper `TenantTx` de 127 e as guardas `*_in_tx` de 128/129 ao slice de workspaces. Consumidor: membro autenticado que lista, cria, lê, atualiza, apaga e troca workspaces da organização da sessão verificada.

## Escopo e não-objetivos

**Escopo**: migrar os seis handlers de `flora-api/src/routes/workspace.rs` — `list_workspaces`, `create_workspace`, `get_workspace`, `update_workspace`, `delete_workspace` e `switch_workspace` — para uma única transação tenant por handler, aberta por `flora_core::rls::begin_tenant(&state.db_pool, org_id)` com `org_id` vindo exclusivamente de `AuthExtractor::require_org()`. Acrescentar métodos inerentes `*_in_tx` (sem tocar nas traits de `flora-core/src/traits/repository.rs`) em `PgWorkspaceRepository` (`find_by_organization_id_in_tx`, `create_in_tx`, `update_in_tx`, `delete_in_tx`; `find_by_id_in_tx` já existe) e em `PgRoleRepository` (`find_by_id_and_organization_in_tx`). A associação do usuário é validada por `PgMembershipRepository::find_by_user_and_organization_in_tx`, já existente.

**Consumidor**: membro autenticado (`AuthExtractor::require_org()` → `find_by_user_and_organization_in_tx()` → `begin_tenant()` → variantes `*_in_tx` → `WorkspaceResponse`/`WorkspaceSwitchResponse`).

**Rotas alcançadas**: `GET /api/v1/workspaces`, `POST /api/v1/workspaces`, `GET /api/v1/workspaces/{workspace_id}`, `PATCH /api/v1/workspaces/{workspace_id}`, `DELETE /api/v1/workspaces/{workspace_id}`, `POST /api/v1/workspaces/{workspace_id}/switch`.

**Não-objetivos (fora de escopo)**:
- Policies, `FORCE ROW LEVEL SECURITY`, roles, credenciais ou migrations em runtime — a prova RLS existe apenas em PostgreSQL 18 descartável (ADR-0005 §3, ADR-0006 §1).
- Alterar DTOs, status HTTP, corpos de resposta, assinatura de rotas, required checks, proteção de branch, deploy ou frontend.
- Alterar as traits de `flora-core/src/traits/repository.rs`; apenas métodos inerentes são acrescentados.
- Alterar `WorkspaceService` (`flora-core/src/services/workspace_service.rs`): os handlers passam a usar o repositório no executor tenant, mas o serviço e sua trait permanecem intactos e disponíveis para os demais consumidores.
- Reordenar os contratos `db_` existentes do leg `workspace`, criar novas funções `db_`, ou elevar o piso `workspace`; os três contratos existentes são **estendidos** no próprio corpo.
- Consultas a `users`/`organizations` dentro da transação tenant: a autenticação ocorre antes do wrapper e essas tabelas ficam fora do escopo RLS por ADR-0005 (§Decisão 1, ressalva de rollout).
- Dependências externas novas. `validator` já é dependência de workspace; passa a ser dependência direta de `flora-api` para validar os inputs no próprio handler, preservando a validação que hoje roda no serviço.

## User Scenarios & Testing *(mandatory)*

### User Story 1 — Operar workspaces dentro da transação tenant (Priority: P1)

Como membro autenticado de uma organização, quero listar, criar, ler, atualizar, apagar e trocar workspaces com todas as consultas executadas na mesma transação vinculada à minha sessão verificada, sem configuração de sessão persistente e sem depender de policy em runtime.

**Why priority**: é o valor central do incremento — estende o padrão já provado em `tasks` (127), nas guardas BOLA (128), em `notifications` (129) e em `channels/messages` (131) ao slice de workspaces, que ainda consulta o `db_pool` diretamente por meio de `WorkspaceService`.

**Independent Test**: exercitar os seis handlers contra PostgreSQL 18 descartável com sessão de membro válida; inspecionar que o `set_config` é a primeira instrução da transação, que todas as leituras/escritas de workspace, associação e role usam o mesmo executor, e que nenhum `set_config` existe fora do wrapper.

**Acceptance Scenarios**:

1. **Given** sessão verificada da org A e membro dessa org, **When** `GET /api/v1/workspaces` é chamado, **Then** a associação é validada por `find_by_user_and_organization_in_tx` no mesmo `TenantTx`, `find_by_organization_id_in_tx(org_id)` lista os workspaces da org A ordenados por `name` e a resposta é `WorkspaceResponse[]` inalterada.
2. **Given** sessão verificada da org A, **When** `POST /api/v1/workspaces` envia nome válido e a role permite `WorkspaceWrite`/`WorkspaceAdmin`, **Then** o input é validado por `validator`, `Workspace::new(org_id, ...)` é criado e `create_in_tx` persiste na mesma transação, respondendo `201 Created` com `WorkspaceResponse` inalterado.
3. **Given** sessão verificada da org A com role sem permissão de escrita, **When** `POST /api/v1/workspaces` é chamado, **Then** o handler responde `Error::Forbidden("Insufficient permissions")` sem executar escrita e a transação é revertida.
4. **Given** sessão verificada da org A e workspace da org A, **When** `GET /api/v1/workspaces/{id}` é chamado, **Then** `find_by_id_in_tx` devolve o workspace e a resposta é `200 OK`; workspace inexistente responde `WorkspaceNotFound` (404).
5. **Given** sessão verificada da org A e workspace da org B, **When** `GET`, `PATCH` ou `DELETE /api/v1/workspaces/{id}` é chamado, **Then** a comparação `workspace.organization_id != org_id` responde `Error::Forbidden("Workspace belongs to a different organization")` sem vazar existência nem executar escrita.
6. **Given** sessão verificada da org A, workspace da org A e role com `WorkspaceWrite`/`WorkspaceAdmin`, **When** `PATCH /api/v1/workspaces/{id}` envia nome válido, **Then** `find_by_id_in_tx` + `update_in_tx` ocorrem na mesma transação com o merge atual de `name`/`description` e `updated_at = Utc::now()`, `reassert()` precede o `commit()` e a resposta é `WorkspaceResponse` inalterado.
7. **Given** sessão verificada da org A, workspace da org A e role com `WorkspaceAdmin`, **When** `DELETE /api/v1/workspaces/{id}` é chamado, **Then** `delete_in_tx` ocorre na mesma transação e a resposta é `204 No Content`; zero linhas afetadas continua mapeando para `WorkspaceNotFound`.
8. **Given** sessão verificada da org A e membro dessa org, **When** `POST /api/v1/workspaces/{id}/switch` referencia workspace da org A, **Then** `find_by_id_in_tx` confirma o workspace e a resposta é `WorkspaceSwitchResponse` inalterada; workspace de outra org responde 403 e inexistente responde `WorkspaceNotFound`.
9. **Given** usuário autenticado que não é membro da org da sessão, **When** qualquer um dos seis handlers é chamado, **Then** `find_by_user_and_organization_in_tx` retorna `None` e o handler responde `Error::Forbidden("Not a member")` antes de qualquer leitura/escrita de workspace.
10. **Given** o role referenciado pela membership não existe na organização, **When** a checagem de permissão é executada (`POST`, `PATCH`, `DELETE`), **Then** o handler responde `Error::RoleNotFound(role_id)` (404), sem consultar o pool.

---

### User Story 2 — Isolamento fail-closed observável nos contratos DB de workspace (Priority: P2)

Como mantenedor, quero que a prova descartável mostre que o GUC tenant escopa leitura e escrita de workspaces, inclusive com GUC ausente ou de outra org e em rotas de mutação, para detectar regressão de isolamento sem ativar RLS em produção.

**Why priority**: torna o isolamento verificável e não vácuo, pré-condição do canário 067 / Fase 2.

**Independent Test**: rodar somente os contratos ignorados `contract::workspace::db::db_` em PostgreSQL 18 descartável e executar a prova GUC ativo/ausente/cross-org; a mutação da policy no DB descartável deve fazer a asserção cross-org falhar.

**Acceptance Scenarios**:

1. **Given** GUC da org A ativo pelo wrapper, **When** o contrato consulta a GUC na transação, **Then** `current_setting('app.current_organization_id', true)` é igual ao UUID da org A, inclusive após `reassert()`, e os três contratos existentes permanecem verdes.
2. **Given** commit da transação tenant, **When** o contrato drena as conexões ociosas do pool com `try_acquire` (após `yield` 5×, mantendo-as em um vetor), **Then** cada conexão tem `current_setting(..., true)` vazio/`NULL` e nenhum valor vaza entre requisições.
3. **Given** GUC ausente ou vazio, **When** o contrato consulta IDs existentes, **Then** zero linhas são retornadas (fail-closed, sem fallback permissivo).
4. **Given** GUC da org B, **When** o contrato consulta workspace da org A, **Then** zero linhas são retornadas.
5. **Given** sessão da org A e workspace da org B, **When** `GET`, `PATCH` e `DELETE` cross-org são exercidos no contrato, **Then** os três respondem 403; um `GET` subsequente do workspace B pela sessão da org B confirma que o `PATCH`/`DELETE` cross-org não alterou nem removeu o recurso.
6. **Given** policy permissiva temporária `USING (true)` no DB descartável, **When** o cenário cross-org é repetido, **Then** a asserção falha, provando que o teste não é vácuo; após restaurar a policy, volta a zero linhas.

---

### User Story 3 — Conservar a autoridade do gate e a API pública (Priority: P3)

Como mantenedor, quero que a migração não altere pisos do gate, contratos existentes nem a forma das respostas HTTP, para que o merge continue exigindo a mesma cobertura e nenhum cliente seja quebrado.

**Why priority**: protege a autoridade do gate (ADR-0003) e evita que uma mudança interna de transação vire mudança de contrato de API.

**Independent Test**: `python3 scripts/ci/check_gate_integrity.py` informa 11 legs / 92 pisos com `workspace=3`; comparar DTOs antes/depois.

**Acceptance Scenarios**:

1. **Given** os três contratos ignorados do leg `workspace`, **When** o oráculo do gate é executado, **Then** informa `gate-integrity: PASS` com 11 legs / 92 pisos e piso `workspace` = 3, sem outro piso alterado e sem `skipped` em required check.
2. **Given** a migração para `TenantTx`, **When** um cliente chama as seis rotas, **Then** status, corpo e campos de `WorkspaceResponse`/`WorkspaceSwitchResponse` permanecem idênticos aos da versão anterior, inclusive a mensagem fixa `"Workspace context switched successfully"`.

---

### Edge Cases

- GUC ausente ou vazio ⇒ `NULL` ⇒ zero linhas; GUC não-vazio e inválido ⇒ erro de cast (`invalid input syntax for type uuid`), fail-closed por erro e não por zero linhas.
- `X-Organization-ID`/`X-Workspace-ID` são seletores não autoritativos: nunca alimentam o GUC; a org vem apenas de `AuthExtractor::require_org()`.
- Sessão sem org ou `jti` revogado: `require_org()` falha antes de abrir a transação.
- `require_org()` é mapeado para `Error::Validation { field: "organization_id" }` exatamente como hoje, antes da transação.
- Workspace de outra org: comparação `workspace.organization_id != org_id` responde 403 e a transação é revertida; nenhuma escrita é executada. A ordem das checagens por handler é preservada: `get_workspace`/`switch_workspace` validam membership antes de ler o workspace; `update_workspace`/`delete_workspace` leem o workspace e comparam a org antes de membership/role.
- Workspace inexistente: `WorkspaceNotFound` (404) em `GET`, `PATCH`, `DELETE` e `switch`; em `DELETE` o mapeamento de zero linhas afetadas permanece.
- Role ausente na organização referenciada pela membership: `RoleNotFound` (404), sem leitura fora da transação.
- Permissão insuficiente: `Error::Forbidden("Insufficient permissions")` (403) com as mesmas regras (`WorkspaceWrite`/`WorkspaceAdmin` no create/update; `WorkspaceAdmin` no delete).
- `PATCH` com corpo inválido (nome vazio ou >255) mantém `Error::Validation` (422) depois das checagens de autorização, na mesma posição relativa em que o `WorkspaceService` validava hoje.
- `reassert()` falhando antes do `COMMIT`: rollback e erro propagado; `commit()`/`rollback()` com erro DB mapeados por `Error::from_sqlx`.
- GUC estritamente local à transação (`set_config(..., true)`): proibidos `SET`, `set_config(..., false)` e fallback permissivo; nada persiste após `commit`/`rollback` nem vaza para outra conexão do pool.
- Sem dependências externas novas, sem `unwrap`/`expect`/`panic`/`unsafe`/`#[allow]`, sem migration de schema e sem mudança em required checks, deploy, proteção de branch ou frontend.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Os seis handlers de `flora-api/src/routes/workspace.rs` DEVEM abrir a transação tenant com `flora_core::rls::begin_tenant(&state.db_pool, org_id)`, com `org_id` obtido exclusivamente de `AuthExtractor::require_org()` e nunca de header, query ou path não autenticado. **Aceite**: existe exatamente uma chamada `begin_tenant` por handler, nenhuma delas recebe `org_id` de outra fonte, e não há `set_config` fora do wrapper.

- **FR-002**: A verificação de associação DEVE usar `PgMembershipRepository::find_by_user_and_organization_in_tx` no executor da transação tenant (não no `db_pool`), preservando a semântica HTTP anterior: membro ausente responde `Error::Forbidden("Not a member")` (403), não um erro de validação. **Aceite**: `list_workspaces`, `create_workspace`, `get_workspace`, `update_workspace`, `delete_workspace` e `switch_workspace` validam membership exatamente uma vez no fluxo tenant; a guarda compartilhada `tenant::ensure_user_in_org_in_tx` não é usada nestas rotas (sua semântica é de `assignee_id`).

- **FR-003**: O lookup de role de `create_workspace`, `update_workspace` e `delete_workspace` DEVE usar o novo método inerente `PgRoleRepository::find_by_id_and_organization_in_tx(conn, id, org_id)` no executor da transação, mantendo `None` ⇒ `Error::RoleNotFound(membership.role_id.to_string())` (404). **Aceite**: as checagens `can_create_workspace` (create) e as permissões inline `WorkspaceWrite`/`WorkspaceAdmin` (update) e `WorkspaceAdmin` (delete) permanecem idênticas; nenhuma consulta de role usa o `db_pool`.

- **FR-004**: `PgWorkspaceRepository` DEVE ganhar métodos inerentes `find_by_organization_id_in_tx(conn, organization_id)`, `create_in_tx(conn, workspace)`, `update_in_tx(conn, id, workspace)` e `delete_in_tx(conn, id)`, e reutilizar o `find_by_id_in_tx(conn, id)` existente, preservando SQL, `ORDER BY name`, `RETURNING` e mapeamento de erro atuais (`rows_affected() == 0` ⇒ `WorkspaceNotFound`). **Aceite**: o SQL e o mapeamento são idênticos aos das implementações da trait; as traits de `flora-core/src/traits/repository.rs` não são alteradas.

- **FR-005**: Cada handler DEVE executar todas as suas consultas de workspace, associação e role no mesmo executor da transação tenant. **Aceite**: nenhum dos seis handlers chama `find_by_id`, `find_by_organization_id`, `create`, `update` ou `delete` diretamente no pool, nem delega a `WorkspaceService` dentro do fluxo tenant; `WorkspaceService` permanece inalterado e compilando.

- **FR-006**: A validação de entrada DEVE ser preservada por `validator` como dependência direta de `flora-api` (`validator.workspace = true`, sem nova dependência externa): `CreateWorkspaceInput`/`UpdateWorkspaceInput` são validados no handler, na mesma posição relativa em que o `WorkspaceService` validava hoje, com o mesmo mapeamento `Error::from(ValidationErrors)`. **Aceite**: nome vazio/>255 continua respondendo `Error::Validation`; `create_workspace` constrói `Workspace::new(org_id, &input.name, input.description)`; `update_workspace` aplica `name`/`description` com `unwrap_or`/`or` sobre o workspace lido e `updated_at = chrono::Utc::now()`.

- **FR-007**: O comportamento de isolamento cross-org DEVE ser preservado em todos os handlers: workspace de outra org ⇒ `Error::Forbidden("Workspace belongs to a different organization")`; workspace ausente ⇒ `WorkspaceNotFound` (404); role ausente ⇒ `RoleNotFound` (404); membership ausente ⇒ 403 "Not a member". **Aceite**: a precedência de erros por handler é a mesma de antes da migração (descrita em Edge Cases), sem consulta fora da transação.

- **FR-008**: Em sucesso, cada handler DEVE chamar `reassert()` antes de `commit()`; em erro do handler após abrir a transação, o helper local `finish_tenant_tx` (copiado de `flora-api/src/routes/channels.rs`) DEVE executar `rollback()` preservando o erro original; falha de `reassert()` DEVE acionar rollback antes de qualquer commit. Todos os erros DEVEM ser mapeados por `flora_core::error::Error::from_sqlx`. **Aceite**: nenhum caminho de erro deixa a transação aberta; falha de `reassert` não chega ao `commit`; o helper é local ao módulo, não um utilitário compartilhado.

- **FR-009**: O GUC `app.current_organization_id` DEVE ser estritamente local à transação: ausente/vazio resulta em zero linhas, inválido resulta em erro, e nenhum valor persiste após `commit`/`rollback` nem vaza entre requisições do pool. **Aceite**: proibidos `SET`, `set_config(..., false)` e qualquer fallback permissivo; a prova descartável confirma binding, reassert, ausência pós-commit e cross-org = 0.

- **FR-010**: A API pública NÃO DEVE mudar: mesmos status (`200`, `201`, `204`, `403`, `404`), mesmos corpos (`WorkspaceResponse` com `id`, `organization_id`, `name`, `description`, `created_at`, `updated_at`; `WorkspaceSwitchResponse` com `workspace_id`, `organization_id`, `name`, `message`) e mesmas rotas. **Aceite**: diff de DTOs e do `create_workspace_router` vazio; contratos `workspace` existentes verdes sem enfraquecer asserções.

- **FR-011**: O contrato `flora-tests/src/contract/workspace.rs` DEVE ser estendido **sem criar novas funções `db_`**: os três testes ignorados existentes (`db_workspace_list_returns_seeded_workspace`, `db_n3_cross_org_role_lookup_rejected`, `db_workspace_isolation_between_orgs`) são mantidos, e a prova nova é acrescentada ao corpo de `db_workspace_isolation_between_orgs` — binding da GUC, `reassert()`, ausência de vazamento pós-commit (drenar conexões ociosas com `try_acquire` enquanto mantidas) e cross-org `GET`/`PATCH`/`DELETE` com 403 e verificação de que o recurso da outra org permanece intacto. **Aceite**: filtro `contract::workspace::db::db_` continua selecionando exatamente 3 testes; nenhuma função `db_` nova; asserções existentes não são removidas nem afrouxadas.

- **FR-012**: O piso `workspace` DEVE permanecer em 3 em `scripts/ci/check_gate_integrity.py` (`FLOORS`) e no `run_leg workspace contract::workspace::db::db_ 3` de `.github/workflows/rust.yml`, com 11 legs / 92 pisos no total; os demais dez pisos NÃO DEVEM mudar e nenhum required check PODE ser condicionado por flag (ADR-0003/ADR-0006). **Aceite**: `gate-integrity: PASS`, `workspace=3`, total 92, nenhum `skipped` em required check.

- **FR-013**: Nenhuma policy, `FORCE`, role, credencial, migration, required check ou deploy DEVE ser aplicado em runtime; a prova RLS ocorre somente em DB descartável, com papéis sem `BYPASSRLS`. **Aceite**: `git diff` não toca migrations/policies/credenciais/workflows.

- **FR-014**: Este incremento NÃO DEVE introduzir dependências externas novas nem `#[allow]`; os lints `deny` do workspace (`unsafe_code`, `missing_docs`, `missing_debug_implementations`, `unreachable_pub`, `unused_results`, `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `allow_attributes`, `unused_qualifications`, `explicit_auto_deref`, `needless_borrow`, `redundant_closure`) permanecem aplicáveis, com `///` nos métodos inerentes públicos. **Aceite**: `cargo fmt --check` e `cargo clippy --workspace --all-targets -- -D warnings` em RC 0, sem novos `#[allow]` e sem linha nova em `Cargo.lock` por dependência externa.

### Key Entities

- **`TenantTx` / `begin_tenant`**: wrapper de 127; primeira instrução fixa o tenant via `set_config(..., true)`, expõe `executor()`, `reassert()`, `commit()` e `rollback()`.
- **Sessão autenticada (`AuthExtractor::require_org()`)**: origem autoritativa do `organization_id` verificado; precede qualquer transação tenant.
- **GUC `app.current_organization_id`**: UUID local à transação usado pela expressão fail-closed `NULLIF(current_setting(..., true), '')::uuid` na prova descartável.
- **Métodos `*_in_tx` de `PgWorkspaceRepository`/`PgRoleRepository`**: mesmo comportamento das operações da trait correspondente, executados no `&mut PgConnection` da transação tenant.
- **`find_by_user_and_organization_in_tx`**: guarda de associação de 128, reutilizada aqui para responder 403 "Not a member" na mesma transação.
- **Workspace e role**: entidades persistidas; a role determina `WorkspaceWrite`/`WorkspaceAdmin` nas rotas de escrita.
- **Contratos `contract::workspace::db::db_*`**: três contratos ignorados protegidos pelo piso `workspace` = 3 do gate.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Os três contratos `contract::workspace::db::db_` passam em PostgreSQL 18 descartável, com zero linhas cross-org e zero vazamento de GUC entre requests.
- **SC-002**: `python3 scripts/ci/check_gate_integrity.py` informa `gate-integrity: PASS` com 11 legs / 92 pisos, piso `workspace` = 3, nenhum outro piso alterado e nenhum required check `skipped`.
- **SC-003**: `cargo fmt --all -- --check` e `cargo clippy --workspace --all-targets -- -D warnings` terminam em RC 0, sem novos `unsafe`, `unwrap`, `expect`, `panic` ou `#[allow]`.
- **SC-004**: A mutação com policy permissiva no DB descartável faz a asserção cross-org falhar; após restaurar a policy e aplicar `NO FORCE` + `DISABLE ROW LEVEL SECURITY` + `DROP POLICY`, as contagens voltam ao baseline registrado no roteiro.
- **SC-005**: Auditoria do código mostra uma única entrada de transação tenant por handler, nenhum `set_config` fora dela, nenhuma consulta de workspace/associação/role diretamente no `db_pool` nos seis handlers, e as guardas de `flora-api/src/tenant.rs` preservadas.
- **SC-006**: As seis rotas devolvem os mesmos status, corpos e DTOs da versão anterior; cross-org `GET`/`PATCH`/`DELETE` continuam 403 e não alteram o recurso alheio.
- **SC-007**: Nenhuma mudança em runtime, credenciais, deploy, configuração de branch, migrations ou frontend; CI remoto e ACR permanecem `[NV]` até execução pelo orquestrador.

## Riscos e mitigações

- **Risco**: duplicar no handler a lógica que hoje vive em `WorkspaceService` (validação, construção, merge de update, mapeamento de erro) pode divergir do serviço. **Mitigação**: copiar a semântica exatamente (`Workspace::new`, `unwrap_or`/`or`, `updated_at = Utc::now()`, `rows_affected` ⇒ `WorkspaceNotFound`) e manter o serviço inalterado para os demais consumidores; os contratos existentes exercitam list/create/isolation.
- **Risco**: transação mais longa por handler (inclui membership e role) elevar tempo de conexão. **Mitigação**: nenhuma chamada externa dentro da transação; `tracing::info!` ocorre após o commit; a segunda consulta sequencial (role) usa o mesmo executor, sem novo checkout.
- **Risco**: `validator` não é hoje dependência direta de `flora-api`; ao mover a validação para o handler, um import ausente quebra o build ou muda o status de erro. **Mitigação**: adicionar `validator.workspace = true` (já é dependência de workspace, sem nova dependência externa) e chamar `input.validate().map_err(Error::from)` na mesma posição relativa do serviço.
- **Risco**: divergência entre os métodos `*_in_tx` e as implementações da trait (SQL/ordenação/`RETURNING`). **Mitigação**: copiar SQL e mapeamento literalmente; `find_by_id_in_tx` já existe e serve de referência de estilo.
- **Risco**: regressão silenciosa de isolamento por teste vácuo. **Mitigação**: mutação com policy permissiva no DB descartável deve fazer o cenário cross-org falhar (SC-004); drenagem do pool após commit detecta GUC residual.
- **Risco**: drift de floors por estender contratos. **Mitigação**: nenhuma função `db_` nova; piso `workspace` = 3 e total 92 em lockstep `FLOORS`↔`run_leg`.
- **Risco**: mudança acidental de resposta HTTP durante a refatoração (ex.: trocar 403 por 404, ou mensagem de switch). **Mitigação**: DTOs, routers e strings intocados; FR-007/FR-010/SC-006 e contratos existentes.

## Assumptions

- PostgreSQL 18 descartável em porta livre, com as migrations de `flora-core/src/migrations/sql/` aplicadas e sem dado de produção; `FLORA_DATABASE__POSTGRES_URL` e `DATABASE_URL` apontam para o mesmo DB (sem registrar valores secretos).
- O wrapper de 127 e as guardas `*_in_tx` de 128/129 já existem e estão verificados; este ciclo apenas os reaproveita no slice `workspaces` (Fase 0e).
- O filtro `WHERE organization_id = ?` da aplicação continua sendo a fronteira primária de isolamento; o wrapper é inofensivo sem policies e não autoriza promoção de RLS (ADR-0006 §2).
- Reaproveitam-se `AppState::db_pool`, `flora_core::error::{Error, Result}`, SQLx, Uuid e `chrono` já presentes; o projeto permanece edit-only neste ciclo, com gates executados pelo orquestrador.
- Os três contratos ignorados do leg `workspace` são preservados como funções; a prova GUC e as mutações cross-org são acrescentadas ao corpo existente, sem elevar o piso do leg.
- `users`/`organizations` permanecem fora do escopo RLS (ADR-0005); a extração de sessão ocorre antes de `begin_tenant`.
- SemVer, changelog e procedimento de rollback deste incremento são registrados no artefato de release do ciclo, não neste spec.
- Resultados não observados permanecem `PENDENTE`/`[NV]` no roteiro/evidência; este documento define critérios, não registra execução.

## Referências

- `docs/adr/0003-autonomous-merge-under-deterministic-gates.md`
- `docs/adr/0005-rls-multi-tenant-fail-closed.md`
- `docs/adr/0006-rollout-rls-sem-required-check-condicional.md`
- `specs/127-rls-tenant-tx/spec.md`, `specs/128-rls-tenant-guards/spec.md`, `specs/129-rls-notifications/spec.md`, `specs/131-rls-channels/spec.md`
- `flora-core/src/rls.rs`, `flora-core/src/repositories/workspace_repository.rs`, `flora-core/src/repositories/role_repository.rs`, `flora-core/src/repositories/membership_repository.rs`
- `flora-api/src/routes/workspace.rs`, `flora-api/src/routes/channels.rs` (padrão `begin_tenant`/`reassert`/`finish_tenant_tx`)
- `flora-core/src/services/workspace_service.rs` (semântica de validação/create/update/delete preservada)
- `flora-tests/src/contract/workspace.rs`, `flora-tests/src/contract/messaging.rs` (padrão de drenagem de GUC pós-commit)
