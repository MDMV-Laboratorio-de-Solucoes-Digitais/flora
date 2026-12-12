# Feature Specification: 204 — Assignee in Task Import (CSV + JSON)

**Feature Branch**: `feat/222-import-assignee` · **Created**: 2026-12-12 · **Status**: In progress
**Decision**: `.specify/assessments/204-import-assignee/decision.md` (`Veredito: go`)
**Constitution**: Flora · **Origin**: follow-up nomeado da spec 198 (PR #814, ciclo 216)

## Goal

Linhas/itens de importação podem declarar `assignee_id`; a tarefa é criada com esse
responsável, sob os mesmos guardas de autorização do create unitário.

## Requirements

- **FR-001**: CSV aceita coluna opcional `assignee_id` (vazia = sem responsável; UUID inválido = linha pulada com `invalid assignee_id: {raw}`); JSON aceita campo opcional `assignee_id` tipado.
- **FR-002**: Antes de criar cada tarefa com responsável, os guardas do create são aplicados (usuário na org da sessão; `TASK_ASSIGN` quando o responsável ≠ criador), deduplicados por conjunto; falha de guard aborta a importação inteira (semântica de autorização, erro propagado).
- **FR-003**: A tarefa criada carrega o `assignee_id` e dispara a mesma notificação best-effort de atribuição do create.
- **FR-004**: Payloads sem o campo seguem válidos e idênticos ao comportamento anterior (contratos pré-existentes verdes, com asserts estendidos — piso do leg inalterado).
