# Feature Specification: 190 — Workspace Export (P1)

**Feature Branch**: `feat/203-workspace-export` · **Created**: 2026-12-11 · **Status**: In progress
**Decision**: `.specify/assessments/190-workspace-export/decision.md` (`Veredito: go`)
**Constitution**: Flora v1.4.0 (Trait-Driven Architecture, tenant isolation, evidence discipline)

## Goal

Um membro da organização baixa, em uma chamada, um JSON completo e ordenado do conteúdo
de um workspace (metadados, membros, tarefas, notas, canais com mensagens e metadados de
arquivos) — portabilidade e backup lógico sem acesso ao banco.

## Requirements

- **FR-001**: `GET /api/v1/workspaces/{workspace_id}/export` exige sessão verificada
  (`AuthExtractor::require_org()`); a org vem sempre da sessão.
- **FR-002**: Autorização por membership na org da sessão (precedente do export de
  tarefas): não-membro → 403 `Forbidden`; workspace inexistente ou de outra org → 422
  `Validation` via `ensure_workspace_in_org_in_tx`.
- **FR-003**: Payload JSON único (`application/json`, attachment
  `flora-workspace-<workspace_id>-export.json`) com `exported_at`, `organization_id`,
  `workspace`, `members`, `tasks`, `notes`, `channels[].messages`, `files` (metadados).
- **FR-004**: Uma única `TenantTx`; lists ordenadas por `created_at ASC, id ASC`;
  soft-deleted excluídos pela semântica dos repositórios.
- **FR-005**: Completude sem truncamento: tasks via `list_all_for_export_in_tx`;
  mensagens/arquivos via `list_all_for_export_in_tx` (fetch completo ordenado); notas via
  listagem completa do workspace.
- **FR-006**: Exclusões explícitas e documentadas: bytes de arquivos (só metadados,
  incluindo checksum quando presente), DMs 1:1, conteúdo soft-deleted.
- **FR-007**: Montagem em memória aceita na v1 (alvo Seed); limitação registrada para
  follow-up de streaming.

## Success criteria

- Contrato DB no leg `workspace`: membro exporta e o JSON contém task/nota/mensagem/
  arquivo semeados; cross-org → 422; não-membro → 403. Piso `workspace` 3→5 lockstep.
- Gates locais verdes (fmt/clippy/gate oráculo com a contagem re-derivada); tríade do PR.
