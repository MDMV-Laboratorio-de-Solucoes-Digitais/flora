# Feature Specification: Repaginação do CI/CD - Fase A (segura)

**Feature Branch**: `feature/175-ci-cd-repaginacao`
**Created**: 2026-12-08
**Status**: Draft
**Input**: instrução obrigatória de repaginação do CI/CD (proposta do operador) + assessment `ci-cd-repaginacao` (Veredito go, ADAPT).

## Contexto

O assessment (`.specify/assessments/ci-cd-repaginacao/decision.md`) concluiu `go` com escopo `ADAPT`: manter a arquitetura de confiança (4 required checks, oráculo de pisos, `strict`) e eliminar desperdício de execução. A Fase A implementa somente mudanças que **não alteram required checks, proteção de branch ou contexto de gate** - portanto dentro da autonomia do agente.

## User Scenarios & Testing

### User Story 1 - Menos runs e menos espera sem perder sinal (Priority: P1)

Como mantenedor, quero que cada commit de feature branch rode a validação uma única vez, que runs superados sejam cancelados e que compilação/banco sejam reaproveitados por cache, mantendo exatamente os mesmos gates.

**Independent Test**: o PR executa o workflow novo; `db-tests` continua rodando os 129 contratos com pisos; `check_gate_integrity.py` continua PASS; as durações caem de forma mensurável.

**Acceptance Scenarios**:

1. **Given** um push em feature branch, **When** o workflow avalia, **Then** só o evento `pull_request` roda (push limitado a `dev`/`main`).
2. **Given** dois pushes rápidos no mesmo PR, **When** o segundo chega, **Then** o run anterior é cancelado (`cancel-in-progress` só em PR).
3. **Given** cache quente, **When** `rust-build`/`db-tests`/`e2e-browser` rodam, **Then** a compilação é reaproveitada (`Swatinem/rust-cache`, chave compartilhada, salvando apenas em `main`).
4. **Given** `db-tests`, **When** o serviço Postgres inicia, **Then** os dados ficam em tmpfs e o initdb não sincroniza (cluster descartável), mantendo os 129 contratos e pisos.
5. **Given** o workflow alterado, **When** `check_gate_integrity.py` roda, **Then** PASS com os mesmos 4 required checks e 129 contratos.
6. **Given** um PR docs-only, **Then** nesta fase ele ainda roda os jobs required (path filtering é Fase B e exige o agregador).

### Edge Cases

- Push em `dev`/`main`: nunca cancelar (fonte de deploy).
- `merge_group`: trigger preparado, sem efeito até a merge queue ser autorizada.
- Cache envenenado/velho: chave inclui lockfile; `save-if` só em `main`.

## Requirements

### Functional Requirements

- **FR-001**: `rust.yml` e `ci.yml` MUST disparar em `pull_request`, `push` apenas em `dev`/`main` e `merge_group`.
- **FR-002**: a concorrência MUST cancelar apenas runs de PR.
- **FR-003**: os jobs Rust MUST usar `Swatinem/rust-cache` com chave compartilhada e `save-if` restrito a `main`.
- **FR-004**: `CARGO_INCREMENTAL=0` MUST estar definido para o CI Rust.
- **FR-005**: o serviço Postgres de `db-tests`/`e2e-browser` MUST usar tmpfs e `POSTGRES_INITDB_ARGS=--no-sync`.
- **FR-006**: o job frontend MUST cachear o install do Bun por `bun.lock` e instalar com `--frozen-lockfile`.
- **FR-007**: nenhum required check, piso, timeout, proteção ou validador de deploy pode ser removido ou enfraquecido.
- **FR-008**: a instrução obrigatória de repaginação MUST ficar registrada no repo para ser aplicada ao próximo ciclo de cada projeto ALVO.

### Non-goals (Fases B/C)

- Path filtering por job + agregador required (muda a semântica do gate; Fase B).
- Merge queue (muda proteção; autorização SE).
- nextest/consolidação das legs DB, sccache, mold, runners pagos (Fase B/C conforme medição).

## Success Criteria

- **SC-001**: `check_gate_integrity.py` PASS (4 required, 129 contratos) com o workflow novo.
- **SC-002**: `check_deploy_workflows.py` e self-test PASS.
- **SC-003**: o próprio PR valida o workflow novo ao vivo (required verdes nos dois eventos).
- **SC-004**: `db-tests` continua 129/129 contratos e `e2e-browser` continua verde.
- **SC-005**: duração por PR medida antes/depois registrada em `evidence.md` (ganho é `[NV]` até medir).
