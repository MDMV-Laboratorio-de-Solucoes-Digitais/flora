# Feature Specification: CI Fase B1 - gating de jobs advisory

**Feature Branch**: `feature/176-ci-advisory-gating`
**Created**: 2026-12-08
**Status**: Draft
**Input**: Fase B1 do assessment `ci-cd-repaginacao`.

## User Scenarios & Testing

### User Story 1 - PRs irrelevantes não pagam jobs pesados advisory (Priority: P1)

Como mantenedor, quero que `e2e-browser` e `supply-chain-vet` só rodem quando o diff pode afetá-los, mantendo os 4 required idênticos.

**Independent Test**: o PR do ciclo roda `changes`; o log mostra `ui=true` (toca o workflow) e `deps=false` (sem paths de dependência), então o e2e executa e o vet é pulado; um PR docs-only futuro deve pular e2e/vet.

**Acceptance Scenarios**:

1. **Given** um PR docs-only, **When** `changes` roda, **Then** `ui=false` e `deps=false`, e e2e/vet são pulados (advisory ausente é permitido).
2. **Given** um PR que toca código Rust/frontend, **When** `changes` roda, **Then** `ui=true` e o e2e executa com cache e lockfile congelado.
3. **Given** um PR que toca `Cargo.lock`, **Then** `deps=true` e o vet executa.
4. **Given** qualquer PR, **Then** os 4 required rodam como hoje.

### Edge Cases

- `dorny` falha: e2e/vet são pulados nesta rodada (advisory); required não é afetado.
- `merge_group`: o filtro usa a base do grupo (v4 suporta).
- Push em dev/main: filtro compara com o commit anterior.

## Requirements

### Functional Requirements

- **FR-001**: job `changes` com outputs `ui`/`deps` em PR, push e merge_group.
- **FR-002**: e2e só com `ui`, cache Bun e `--frozen-lockfile`.
- **FR-003**: vet só com `deps`.
- **FR-004**: nenhum required muda.
- **FR-005**: conjuntos `ui`/`deps` conservadores (todo código relevante).

### Non-goals

Gating dos required, agregador, merge queue.

## Success Criteria

- **SC-001**: gate integrity PASS (129).
- **SC-002**: deploy contract + self-test PASS.
- **SC-003**: PR do ciclo verde com `changes` executando.
- **SC-004**: skip em docs-only provado quando ocorrer (`[NV]` até lá).
