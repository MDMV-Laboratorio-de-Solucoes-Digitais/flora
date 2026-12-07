# Feature Specification: Import/Export de tarefas em CSV

**Feature Branch**: `feature/171-tasks-import-export`
**Created**: 2026-12-07
**Status**: Draft
**Input**: item P1 "import/export" do `OBJETIVO.md`.

## User Scenarios & Testing

### User Story 1 - Levar tarefas para fora e de volta (Priority: P1)

Como usuário de um workspace, quero exportar minhas tarefas em CSV para analisá-las numa planilha e importar um CSV para criar tarefas em lote.

**Why this priority**: é o item P1 explícito de import/export e destrava migração e backup.

**Independent Test**: contrato DB exporta um workspace com tarefas e confere o CSV; importa um CSV misto (válidas e inválidas) e confere o sumário e as linhas criadas.

**Acceptance Scenarios**:

1. **Given** um workspace com tarefas, **When** o membro exporta, **Then** recebe CSV com cabeçalho e apenas tarefas ativas daquele workspace/org.
2. **Given** um CSV válido, **When** o membro importa, **Then** as tarefas são criadas no workspace e o sumário informa `imported`.
3. **Given** linhas inválidas (título vazio/longo, status desconhecido), **When** importa, **Then** as válidas entram, as inválidas são contadas em `skipped` com erro por linha.
4. **Given** um não membro ou workspace de outra org, **When** chama export/import, **Then** recebe `403`/`422` sem vazar dados.

### Edge Cases

- Campos com vírgula, aspas e quebra de linha (citados) round-trip.
- CRLF e BOM no início do arquivo.
- Cabeçalho sem `title` → `422`.
- Arquivo ausente/`workspace_id` ausente → `422`.

## Requirements

### Functional Requirements

- **FR-001**: exportar tarefas ativas do workspace como `text/csv` com cabeçalho estável.
- **FR-002**: importar multipart e criar as tarefas válidas, retornando `{imported, skipped, errors}`.
- **FR-003**: validar título, descrição e status por linha, sem abortar as demais.
- **FR-004**: parser/serializador RFC 4180 mínimo com testes unitários.
- **FR-005**: UI de exportar/importar em `/tasks`.

### Non-goals

Atribuído, IDs externos, upsert, JSON.

## Success Criteria

- **SC-001**: gates Rust verdes.
- **SC-002**: 2 contratos DB verdes em PG18.
- **SC-003**: gates frontend verdes.
- **SC-004**: gate autoritativo PASS (126).
