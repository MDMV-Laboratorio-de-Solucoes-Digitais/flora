# Feature Specification: 185 — renomear/apagar canais com permissão

**Feature Branch**: `feature/185-channel-manage`
**Created**: 2026-12-09
**Status**: Draft
**Input**: `channel:delete` declarado sem enforcement (enum/seed/UI options); assessment 185.

## User Scenarios & Testing

### US1 - Membro renomeia canal (P1)

Como membro com `channel:write`, renomeio um canal do meu workspace.

### US2 - Só quem tem `channel:delete` (ou admin) apaga (P1)

Como administrador, apago um canal (mensagens em cascata); o Member do
seed **não** apaga (sem `channel:delete`), como já ocorre com delete de
mensagem própria.

**Acceptance Scenarios**:

1. Given Member (channel:write), when PATCH nome válido, then 200 com novo nome.
2. Given Member sem channel:delete, when DELETE, then 403 e o canal permanece.
3. Given admin (wildcard/admin), when DELETE, then 204 e mensagens somem (cascade).
4. Given Viewer, when PATCH/DELETE, then 403.
5. Given canal de outra org, when PATCH/DELETE, then erro de acesso/não-encontrado (sem vazar existência além do padrão atual).
6. Given nome vazio/>255, when PATCH, then 422.

## Requirements

- FR-001: `PATCH /api/v1/channels/{id}` renomeia com
  `channel:write|workspace:admin|org:admin`; nome trim obrigatório ≤255.
- FR-002: `DELETE /api/v1/channels/{id}` apaga (cascade FK) com
  `channel:delete|workspace:admin|org:admin`; 204.
- FR-003: métodos `_in_tx` org-scoped no PgChannelRepository
  (update_name/delete por id+organization_id); handlers na tx do tenant.
- FR-004: frontend expõe renomear/apagar na lista de canais, gated pelas
  mesmas listas via PermissionStore.
- FR-005: contratos provam a matriz; floor messaging 12->13 (total 138).

## Success Criteria

- Contratos messaging verdes em PG18 local e no CI do PR; frontend check/lint/Vitest verdes; oracle 138 PASS.
