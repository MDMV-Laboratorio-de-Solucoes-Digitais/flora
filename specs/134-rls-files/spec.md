# Feature Specification: Files na transação tenant (RLS Fase 0g)

**Feature Branch**: `feature/134-rls-files`

**Created**: 2026-12-01

**Status**: Draft

**Input**: Ciclo 134 — Fase 0g do RLS (ADR-0005 fail-closed, ADR-0006 rollout em duas etapas): aplicar o wrapper `TenantTx` de 127 e as guardas `*_in_tx` de 128 ao slice de arquivos. Consumidor: membro autenticado que envia, lista, lê, baixa ou apaga arquivos da organização/workspace da sessão verificada.

## Escopo e não-objetivos

**Escopo**: migrar os seis handlers de `flora-api/src/routes/files.rs` — `POST /api/v1/files/upload`, `POST /api/v1/files`, `GET /api/v1/files/{id}`, `GET /api/v1/files/download/{id}`, `DELETE /api/v1/files/{id}` e `GET /api/v1/files` — para uma transação tenant por request, com `org_id` vindo exclusivamente de `AuthExtractor::require_org()`. Membership e workspace são validados com `ensure_user_in_org_in_tx` e `ensure_workspace_in_org_in_tx` no mesmo executor. As operações de banco usam métodos `*_in_tx` do `FileRepository`/`FileService`. O upload multipart estagia os bytes no storage **antes** da transação curta de persistência, para não manter uma conexão do pool durante o streaming.

**Consumidor**: membro autenticado (`AuthExtractor::require_org()` → `begin_tenant()` → guards `*_in_tx` → `FileService::*_in_tx` → `finish_tenant_tx()`).

**Rotas alcançadas**: `/api/v1/files` (GET/POST), `/api/v1/files/upload`, `/api/v1/files/{id}` (GET/DELETE), `/api/v1/files/download/{id}` e `/api/v1/files/{id}/download`.

**Não-objetivos**:
- Policies, `FORCE ROW LEVEL SECURITY`, roles PG, connection string, credenciais ou migrations em runtime — a prova RLS existe apenas em PostgreSQL 18 descartável (ADR-0005 §3, ADR-0006 §1).
- Alterar DTOs (`FileResponse`, `FileAttachmentResponse`, `ListFilesQuery`, `UploadFileRequest`), status HTTP, rotas, limites, quota, storage local, SHA-256, download, frontend, required checks, proteção de branch, deploy ou tag.
- Trocar storage local por S3/RustFS; purge/cleanup assíncrono além do cleanup best-effort já existente.
- Novas funções `db_` no contrato de arquivos; o piso `files=8` permanece e a prova nova é acrescentada a um teste existente.
- Migrar `rbac`, `org`, `hitl` ou `select-organization` neste ciclo.

## User Scenarios & Testing *(mandatory)*

### User Story 1 — Operações de arquivo sob a transação tenant (Priority: P1)

Como membro autenticado de uma organização, quero que listar, ler, baixar, apagar e criar metadados de arquivos execute todas as consultas de banco na mesma transação vinculada à minha sessão verificada.

**Why priority**: é o valor central do incremento — fecha a lacuna de tenancy do módulo de arquivos, que ainda usa o pool diretamente.

**Independent Test**: chamar as seis rotas contra PostgreSQL 18 descartável com sessão de membro válida; inspecionar que membership, workspace e operações de arquivo usam o executor do `TenantTx`, que `set_config` é a primeira instrução e que nenhuma consulta de arquivo usa o `db_pool` no handler.

**Acceptance Scenarios**:

1. **Given** sessão verificada da org A e membro dela, **When** `GET /api/v1/files?workspace_id=W` é chamado, **Then** membership e workspace são validados no `TenantTx`, a listagem usa `find_by_workspace_id_in_tx` e a resposta é `200` com o mesmo DTO/ordem/limite.
2. **Given** sessão da org A e arquivo da org A, **When** `GET /api/v1/files/{id}`, `GET /api/v1/files/download/{id}` ou `GET /api/v1/files/{id}/download` é chamado, **Then** o metadata é lido no `TenantTx`; o download abre o storage após o commit e preserva headers, bytes e nome.
3. **Given** sessão da org A e arquivo da org A, **When** `DELETE /api/v1/files/{id}` é chamado pelo owner, **Then** o metadata é lido, o storage é limpo best-effort e `soft_delete_in_tx` executa no mesmo `TenantTx`, retornando `204`.
4. **Given** sessão da org A e arquivo da org A, **When** `DELETE` é chamado por não-owner, **Then** `403` é retornado sem soft-delete.
5. **Given** sessão da org A e workspace da org A, **When** `POST /api/v1/files` (metadata) é chamado, **Then** a quota e o insert executam no `TenantTx` e `201` é retornado com o mesmo DTO.
6. **Given** sessão da org A e workspace da org A, **When** `POST /api/v1/files/upload` é chamado com multipart, **Then** os bytes são estagiados no storage, membership/workspace são validados no `TenantTx`, `create_with_quota_in_tx` persiste metadata/quota e `201` é retornado; em erro de validação/DB, o arquivo estagiado é removido best-effort.
7. **Given** sessão da org A e workspace da org B, **When** qualquer rota de arquivo é chamada, **Then** a guarda `ensure_workspace_in_org_in_tx` ou o filtro `organization_id` falha fechado e nenhum dado da org B é retornado.
8. **Given** usuário autenticado que não é membro da org da sessão, **When** qualquer rota de arquivo é chamada, **Then** `403 "Not a member"` é retornado e a transação é revertida.
9. **Given** upload com nome inválido, MIME não permitido, arquivo vazio ou quota excedida, **When** a rota é chamada, **Then** os erros e status existentes são preservados e nenhum metadata é persistido.

### User Story 2 — Upload sem transação longa (Priority: P2)

Como mantenedor, quero que o streaming do upload não mantenha uma conexão do pool aberta, para evitar exaustão sob clientes lentos.

**Why priority**: o upload é a única operação com I/O de rede/disco prolongado; uma transação longa degradaria o Seed.

**Independent Test**: inspecionar o fluxo do handler e o teste de upload; o `FileService` deve separar `stage_upload` (storage/sniff) de `persist_staged_upload_in_tx` (DB/quota), e a transação deve abrir somente depois do staging.

**Acceptance Scenarios**:

1. **Given** um upload multipart válido, **When** o handler lê o campo `file`, **Then** ele grava os bytes em storage e obtém `StagedUpload` sem abrir transação de banco.
2. **Given** um `StagedUpload`, **When** a validação tenant falha, **Then** o arquivo estagiado é removido best-effort e nenhum metadata é persistido.
3. **Given** um `StagedUpload` e validação OK, **When** a persistência falha, **Then** o cleanup é best-effort e o erro original é preservado.

### User Story 3 — Prova de GUC e não vazamento (Priority: P3)

Como mantenedor, quero provar que o GUC tenant é vinculado, reafirmado e não vaza após commit/rollback.

**Independent Test**: executar a prova descartável com `files` e `begin_tenant`; GUC ativo, ausente, cross-org, mutação permissiva e pós-commit.

**Acceptance Scenarios**:

1. **Given** GUC da org A ativo, **When** a transação consulta `files`, **Then** apenas linhas da org A são visíveis sob policy restritiva descartável.
2. **Given** GUC ausente ou da org B, **When** a consulta roda, **Then** zero linhas da org A são visíveis.
3. **Given** uma policy permissiva `USING (true)` no DB descartável, **When** a asserção cross-org roda, **Then** ela falha (prova de não vacuidade); restaurada a policy, volta a zero.
4. **Given** `reassert()` antes do commit, **When** o commit ocorre, **Then** o GUC não persiste na conexão seguinte.

### Edge Cases

- Upload sem `workspace_id`, com UUID inválido, campo `file` ausente ou múltiplos arquivos.
- Nome com `/`, `\`, `..`, NUL ou apenas pontos.
- MIME declarado não permitido; MIME detectado não permitido.
- Arquivo vazio; arquivo acima do limite de upload/quota de org/workspace.
- Arquivo soft-deleted; get/download devem retornar `404`.
- Delete por não-owner; delete de arquivo de outra org.
- Listagem com `limit=0`, `limit>100`, `workspace_id` ausente.
- Erro de DB após storage já escrito; cleanup best-effort.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Todas as rotas de arquivos MUST abrir uma única `TenantTx` de escrita por request, com `org_id` derivado de `require_org()`.
- **FR-002**: Membership MUST ser validado com `ensure_user_in_org_in_tx`, preservando `403 "Not a member"`.
- **FR-003**: `workspace_id` MUST ser validado com `ensure_workspace_in_org_in_tx` antes de listar/criar/upload.
- **FR-004**: `get`, `list`, `create_with_quota` e `soft_delete` MUST usar o executor do `TenantTx`.
- **FR-005**: O upload MUST estagiar bytes fora da transação e persistir metadata/quota em transação curta.
- **FR-006**: `reassert()` MUST ocorrer antes do commit; erro MUST causar rollback.
- **FR-007**: DTOs, rotas, status, headers, limites, quota e comportamento de download MUST permanecer idênticos.
- **FR-008**: Cross-org e não-membro MUST falhar fechado sem revelar existência de recursos.
- **FR-009**: `FileRepository` MUST ganhar `find_by_id_in_tx`, `find_by_workspace_id_in_tx`, `create_with_quota_in_tx` e `soft_delete_in_tx`.
- **FR-010**: `FileService` MUST ganhar variantes `*_in_tx` e staging/persistência separados.
- **FR-011**: O contrato `contract::files::db_` MUST permanecer com 8 funções e passar 8/8.
- **FR-012**: A prova descartável MUST cobrir GUC ativo, ausente, cross-org, mutação e não vazamento.
- **FR-013**: O gate `check_gate_integrity.py` MUST permanecer PASS com 11 legs / 92.
- **FR-014**: Nenhuma policy/FORCE, migration, credencial, workflow, required check ou arquivo de frontend pode ser alterado.

### Key Entities

- **File**: metadata (`id`, `organization_id`, `owner_id`, `workspace_id`, `file_type`, `name`, `size_bytes`, `storage_path`, `checksum`, `metadata`, `is_deleted`).
- **StagedUpload**: arquivo + `storage_path` após streaming/sniff, ainda sem metadata persistido.
- **TenantTx**: transação com GUC `app.current_organization_id` e `reassert()`/`commit()`/`rollback()`.
- **Workspace/Membership**: guards de autorização derivados da sessão.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 8/8 contratos `contract::files::db_` passam em PostgreSQL 18 descartável.
- **SC-002**: `cargo test --workspace` mantém 148 passed / 0 failed / 92 ignored (ou superior, se novos testes forem adicionados).
- **SC-003**: `check_gate_integrity.py` retorna PASS, 11 legs / 92 pisos.
- **SC-004**: Prova descartável de RLS para `files` retorna GUC ativo, ausente, cross-org, mutação e pós-commit conforme esperado.
- **SC-005**: Nenhum path de frontend, migration, workflow, required check, credencial ou deploy é alterado.

## Assumptions

- `PgFileRepository` é a única implementação de produção de `FileRepository`; adicionar métodos à trait é seguro.
- O `pg_advisory_xact_lock` de quota funciona no executor tenant e libera no commit/rollback.
- O storage local permite cleanup best-effort idempotente o suficiente para o fluxo de erro.
- O RLS runtime continua inerte; a prova usa policies descartáveis e não altera o banco de produção.
