# Decision — 134: files na transação tenant

- **Slug**: `134-rls-files`
- **Decided**: 2026-12-01
- **Verdict**: go
- **Artifacts reviewed**: `intake.md`, `research.md`, `define.md`, `shape.md`, `specs/134-rls-files/spec.md` (a criar no handoff)

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | strong | `files.rs` ainda usa `db_pool` em seis handlers; tasks/notifications/channels/workspaces/search já usam `TenantTx`. |
| Evidence strength | strong | Código, contratos de arquivos e padrão dos ciclos 127–133 com provas de GUC reproduzíveis. |
| Value vs. inaction | strong | Fecha a Fase 0g e remove uma inconsistência de tenancy antes da Fase 4 do ADR-0006. |
| Feasibility / appetite | adequate | Exige refactor do `FileService` e métodos `*_in_tx`, mas sem migration, dependência nova ou mudança de contrato público. |
| Strategic fit | strong | Avança o RLS-01 e mantém o Seed Postgres-first, com storage local e sem policies em runtime. |
| Risk posture | adequate | O risco principal (transação longa no upload) é mitigado por staging fora da transação e cleanup em erro. |

## Verdict & Rationale

**go** para a Opção A. O comportamento observável é claro, o consumidor é nomeado, a prova é determinística e o blast radius fica restrito a rotas/serviço/repositório/testes de arquivos. O ciclo não ativa RLS em runtime e não altera deploy, tag, required checks ou credenciais.

## If needs-clarification

Nenhuma pergunta bloqueante.

## If go — Handoff to `/speckit.specify`

- **Problem**: file DB operations outside `TenantTx`; upload streaming must not hold a transaction.
- **Chosen approach**: `*_in_tx` repository/service methods, staging outside tx, short write tx with GUC, `finish_tenant_tx`.
- **In scope**: `flora-api/src/routes/files.rs`, `flora-core/src/repositories/file_repository.rs`, `flora-core/src/services/file_service.rs`, `flora-core/src/traits/repository.rs`, `flora-tests/src/contract/files.rs`, SDD artifacts.
- **Out of scope**: policies/FORCE runtime, S3/RustFS, frontend, deploy, tag, new `db_` functions, DTO/status changes.
- **Success metrics**: 8 file contracts passed, gate 11/92, GUC proof active/absent/cross-org/mutation/no-leak, diff hygiene.
