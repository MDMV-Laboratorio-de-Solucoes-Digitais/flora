# Feature Specification: Notas markdown leves por workspace

**Feature Branch**: `feature/172-notes`
**Created**: 2026-12-07
**Status**: Draft
**Input**: P1 "notas/docs markdown leves" do `OBJETIVO.md`.

## User Scenarios & Testing

### User Story 1 - Registrar e editar conhecimento do workspace (Priority: P1)

Como membro de um workspace, quero criar notas com título e conteúdo markdown, editá-las e excluí-las, para registrar decisões e runbooks ao lado das tarefas.

**Why this priority**: é o item P1 de documentos leves e a primeira fatia da Fase 7, sem CRDT.

**Independent Test**: contrato DB cria, lista, lê, edita e exclui uma nota do workspace; outra org não a vê.

**Acceptance Scenarios**:

1. **Given** um membro do workspace, **When** cria uma nota válida, **Then** ela aparece na listagem do workspace.
2. **Given** uma nota, **When** outro membro do mesmo workspace a lê/edita, **Then** vê o conteúdo atualizado.
3. **Given** uma nota de outra org, **When** tento lê-la, **Then** recebo `404`/`403` sem vazar conteúdo.
4. **Given** uma nota, **When** é excluída, **Then** some da listagem e da leitura.
5. **Given** um título vazio ou conteúdo > 50.000, **When** salvo, **Then** recebo `422` no campo.

### Edge Cases

- Conteúdo com HTML/script: o preview escapa antes de aplicar o markdown.
- Workspace de outra org no `workspace_id`: guard `422`.
- Nota já excluída: leitura/edição `404`.

## Requirements

### Functional Requirements

- **FR-001**: CRUD de nota por membro do workspace, org da sessão e workspace validado.
- **FR-002**: listar por workspace e ler por id, sem cruzar orgs.
- **FR-003**: validar título 1–255 e conteúdo ≤ 50.000.
- **FR-004**: exclusão suave e invisível depois.
- **FR-005**: UI `/notes` com lista, editor, preview markdown seguro e exclusão.

### Non-goals

CRDT/colaboração, versões, anexos, pastas, compartilhamento fino.

## Success Criteria

- **SC-001**: gates Rust verdes.
- **SC-002**: leg `notes` com 2 contratos verdes em PG18.
- **SC-003**: gates frontend verdes, incluindo escape do renderer.
- **SC-004**: `check_gate_integrity.py` PASS com a nova leg.
