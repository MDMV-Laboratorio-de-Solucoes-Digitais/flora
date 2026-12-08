# Feature Specification: Busca de notas

**Feature Branch**: `feature/174-notes-search`
**Created**: 2026-12-07
**Status**: Draft
**Input**: notas do ciclo 172 ausentes da busca.

## User Scenarios & Testing

### User Story 1 - Achar uma nota pela busca (Priority: P1)

Como membro de um workspace, quero buscar um termo e ver minhas notas entre mensagens, tarefas e arquivos.

**Independent Test**: contrato cria uma nota com termo único, chama `/search?q=` e recebe `result_type: "note"`; outra org não recebe; após delete, some.

**Acceptance Scenarios**:

1. **Given** uma nota ativa, **When** busco um termo do título/conteúdo, **Then** ela aparece como `note` com snippet.
2. **Given** `type=note`, **Then** só notas retornam.
3. **Given** nota de outra org ou excluída, **Then** não aparece.

### Edge Cases

- Termo com separadores `- . _`: normalização igual à das outras entidades.
- Query vazia: resultado vazio (comportamento existente).

## Requirements

### Functional Requirements

- **FR-001**: notas ativas da org/workspace entram na busca.
- **FR-002**: filtro `type` aceita `note`/`notes`.
- **FR-003**: isolamento por org e exclusão suave.
- **FR-004**: label `note` no frontend.

### Non-goals

Ranking semântico, highlights, Meilisearch.

## Success Criteria

- **SC-001**: gates Rust verdes.
- **SC-002**: contrato de busca de nota verde (leg `search` 9).
- **SC-003**: gate autoritativo PASS (129).
- **SC-004**: frontend verde.
