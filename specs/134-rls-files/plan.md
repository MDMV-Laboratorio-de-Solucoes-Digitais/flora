# Implementation Plan: Files na transação tenant (RLS Fase 0g)

**Branch**: `feature/134-rls-files` | **Date**: 2026-12-01 | **Spec**: `specs/134-rls-files/spec.md`

## Summary

Migrar o slice de arquivos para `TenantTx`, reutilizando o wrapper de 127 e as guardas de 128. O `FileService` separa staging de bytes (fora da transação) da persistência de metadata/quota (transação curta). `FileRepository` ganha métodos `*_in_tx`. As rotas usam `begin_tenant`, guards `*_in_tx`, `finish_tenant_tx` e preservam DTOs/status.

## Technical Context

- **Language/Version**: Rust 1.98.1, edition 2024.
- **Primary Dependencies**: Axum, sqlx/PostgreSQL 18, tokio; sem dependência nova.
- **Storage**: local filesystem; streaming + SHA-256 + quota transacional.
- **Testing**: `cargo test`, contratos `#[ignore]` em PostgreSQL 18 descartável, `check_gate_integrity.py`.
- **Target Platform**: Linux server (Seed/VPS).
- **Project Type**: workspace Rust (API + core + tests).
- **Performance Goals**: não manter conexão do pool durante upload; transação curta para persistência; sem regressão de latência/limites.
- **Constraints**: RLS runtime inerte; sem policies/FORCE; sem mudança de contrato público; sem `#[allow]`; `unsafe_code` proibido.
- **Scale/Scope**: seis handlers de arquivos, quatro métodos de repositório, quatro métodos de serviço, um contrato existente estendido.

## Constitution Check

- **I. Debloat/VPS**: sem dependência nova; storage local preservado.
- **II. VPS Test**: fluxo continua funcionando com Flora + PostgreSQL; sem serviço extra.
- **III. Trait-Driven**: métodos `*_in_tx` na trait `FileRepository`; `FileService` permanece o seam.
- **IV. Rigor**: `unsafe_code`, `unwrap`, `expect`, `panic`, `todo` e `allow_attributes` continuam proibidos; sem `#[allow]`.
- **V. SDD/TDD**: assessment/spec/plan/checklist/tasks/analyze/converge/validate/release produzidos; contratos DB antes/depois.
- **VI. Commits/PR**: commits conventional, paths explícitos, PR para `dev`, ACR independente, merge só após checks + evidência.

**Gate**: sem violação; o ciclo não altera política, gate ou required checks.

## Project Structure

### Documentation

```text
specs/134-rls-files/{spec,clarify,plan,checklist,tasks,analyze,converge}.md
.specify/assessments/134-rls-files/{intake,research,define,shape,decision}.md
.specify/validations/134-rls-files/{test-roadmap,evidence,validate}.md
.specify/releases/134-rls-files/release.md
```

### Source Code

```text
flora-api/src/routes/files.rs
flora-core/src/repositories/file_repository.rs
flora-core/src/services/file_service.rs
flora-core/src/traits/repository.rs
flora-tests/src/contract/files.rs
```

## Phases

### Phase 0 — Research/Design

- Confirmar padrão `TenantTx`/`finish_tenant_tx` nos ciclos 127–133.
- Definir staging/persistência do upload.
- Definir métodos `*_in_tx` e preservação de SQL/bindings.

### Phase 1 — Repository/Service

- Adicionar métodos à trait e ao `PgFileRepository`.
- Refatorar `FileService` para `stage_upload`, `persist_staged_upload_in_tx`, `create_file_in_tx`, `get_file_in_tx`, `list_files_in_tx`, `delete_file_in_tx`.
- Manter `upload_file`/`create_file` antigos para compatibilidade de chamadas existentes (se houver) ou adaptar call sites.

### Phase 2 — Routes

- Adicionar `finish_tenant_tx`, `require_org_uuid`, `ensure_member_in_tx`.
- Migrar os seis handlers.
- Garantir cleanup de staging em erro e commit/rollback correto.

### Phase 3 — Tests/Evidence

- Estender `contract::files` com prova de GUC sem nova função `db_`.
- Rodar fmt/clippy/deny, workspace tests, 8 contratos, gate.
- Prova descartável de policies `files` (GUC/mutação/no-leak).
- Escrever `evidence.md`, `validate.md`, `release.md`.

## Verification

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check bans licenses sources
cargo test --workspace
cargo test -p flora-tests 'contract::files::db_' -- --ignored --test-threads=1
python3 scripts/ci/check_gate_integrity.py
```

## Risks

- Refactor do upload pode alterar cleanup/logs; mitigado por testes de contrato e diff focado.
- Transação curta pode falhar após bytes estagiados; cleanup best-effort.
- A prova de RLS depende de DB descartável; não ativa policies em runtime.
