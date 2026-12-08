# Feature Specification: Round-trip do CSV de tarefas

**Feature Branch**: `feature/173-csv-roundtrip`
**Created**: 2026-12-07
**Status**: Draft
**Input**: ACR do #643 (L2) - o prefixo `'` do export não é revertido no import.

## User Scenarios & Testing

### User Story 1 - Backup e restauração sem corromper títulos (Priority: P1)

Como usuário, quero exportar minhas tarefas e reimportar o CSV sem que títulos iniciados por `=`, `+`, `-` ou `@` ganhem um `'` extra.

**Independent Test**: testes unitários do par e contrato de import com `'=SUM(A1)`.

**Acceptance Scenarios**:

1. **Given** um título `- bugfix`, **When** exporto e reimporto, **Then** o título volta a `- bugfix`.
2. **Given** um título `'texto`, **When** reimporto, **Then** permanece `'texto`.
3. **Given** uma planilha com `'=SUM(A1)` no título, **When** importo, **Then** a tarefa é criada como `=SUM(A1)`.

### Edge Cases

- String vazia e valores sem prefixo: inalterados.
- Título legítimo `'=x`: vira `=x` (limitação documentada).

## Requirements

### Functional Requirements

- **FR-001**: export neutraliza `= + - @` iniciais com `'`.
- **FR-002**: import restaura `'` inicial seguido de um desses caracteres.
- **FR-003**: demais valores passam inalterados.
- **FR-004**: simetria provada por testes.

### Non-goals

Preservar `'=x` legítimo, outros formatos/entidades.

## Success Criteria

- **SC-001**: gates Rust verdes.
- **SC-002**: contrato de import prova `'=SUM(A1)` → `=SUM(A1)`.
- **SC-003**: gate autoritativo PASS sem mudança de piso.
