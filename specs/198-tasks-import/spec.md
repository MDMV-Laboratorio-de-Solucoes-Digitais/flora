# Feature Specification: 198 — JSON Task Import (backend v1)

**Feature Branch**: `feat/216-tasks-import` · **Created**: 2026-12-11 · **Status**: In progress
**Decision**: `.specify/assessments/198-tasks-import/decision.md` (`Veredito: go`)
**Constitution**: Flora · **Origin**: item P1 import/export do ROADMAP (export fechado nos ciclos 190/204; import CSV existente)

## Goal

`POST /api/v1/tasks/import/json` cria tarefas em bulk a partir de um array JSON,
com exatamente a mesma semântica por item, guardas e resumo do import CSV existente.

## Requirements

- **FR-001**: Validação por item é função única compartilhada (`validate_import_row`) usada por CSV e JSON: título obrigatório ≤255, descrição ≤5000 (vazia ⇒ `None`), status via `TaskStatus::from_str` com default `Todo`; mensagens de erro idênticas às atuais do CSV.
- **FR-002**: Handler JSON exige sessão/org (mesmo mapeamento de erro do CSV), membership, workspace na org da sessão e permissão `TASK_WRITE` — tudo dentro da mesma `TenantTx`; workspace cross-org ⇒ 422 sem criar nada.
- **FR-003**: Itens inválidos são pulados com `{line: posição 1-based no array, message}`; válidos são criados; resposta `TaskImportSummary` `{imported, skipped, errors}` em 200 (erro de banco aborta a tx como no CSV).
- **FR-004**: Body limitado ao mesmo teto do CSV (10MiB); payload sem `workspace_id`/`tasks` segue o 422 padrão do extractor `Json` do axum.
- **FR-005**: Contrato DB novo no leg `tasks` (2 válidas com status, 2 puladas nas posições exatas, cross-org 422) com piso 13→14 lockstep; contrato do CSV verde sem alteração de asserções (validação extraída semântica-idêntica).
