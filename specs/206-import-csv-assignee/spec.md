# Feature Specification: 206 — Import CSV Assignee (form field)

**Feature Branch**: `feat/224-import-csv-assignee` · **Created**: 2026-12-12 · **Status**: In progress
**Decision**: `.specify/assessments/206-import-csv-assignee/decision.md` (`Veredito: go`)
**Constitution**: Flora · **Origin**: assimetria registrada na spec 205 (PR #831, ciclo 223)

## Goal

O import CSV aceita um `assignee_id` opcional no multipart, aplicado às linhas sem
responsável na coluna — paridade com o seletor de responsável do import JSON.

## Requirements

- **FR-001**: Campo de formulário `assignee_id` opcional no `POST /api/v1/tasks/import`; UUID inválido ⇒ 422 (`assignee_id must be a valid UUID`), nada criado.
- **FR-002**: Linha sem coluna ou com célula vazia recebe o valor do formulário; célula com UUID (válido ou inválido) segue a semântica atual da spec 204 (válido vence; inválido pula a linha).
- **FR-003**: Guardas e notificação são exatamente os da spec 204 (membro da org + `TASK_ASSIGN` p/ outro usuário, falha aborta a importação).
- **FR-004**: A UI anexa o campo ao subir o CSV somente quando o seletor da spec 205 está preenchido; JSON inalterado.
