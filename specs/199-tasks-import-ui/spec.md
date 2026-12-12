# Feature Specification: 199 — JSON Task Import UI

**Feature Branch**: `feat/217-tasks-import-ui` · **Created**: 2026-12-11 · **Status**: In progress
**Decision**: `.specify/assessments/199-tasks-import-ui/decision.md` (`Veredito: go`)
**Constitution**: Flora · **Origin**: follow-up nomeado da spec 198 (PR #814, ciclo 216)

## Goal

Na página de tarefas, importar um arquivo JSON de tarefas pelo endpoint da spec 198,
com o mesmo resumo e tratamento de erros do import CSV existente.

## Requirements

- **FR-001**: Botão "Importar JSON" visível sob as mesmas condições do Importar CSV (`canWriteTasks` + workspace selecionado + não-importando), abrindo seletor de arquivo `.json`.
- **FR-002**: Arquivo é lido e parseado no cliente; aceita array puro ou envelope `{tasks:[...]}`; JSON inválido ou forma inesperada falha com mensagem pt-BR própria sem chamar a API.
- **FR-003**: Itens válidos são enviados a `POST /api/v1/tasks/import/json` com o `workspace_id` selecionado; o resumo usa `tasks.imported` + até 3 erros `L{n}: mensagem` (n = posição 1-based), recarregando o board ao final.
- **FR-004**: Falhas da API usam `apiErrorMessage(..., 'error.importTasks')` como o fluxo CSV; estado `isImporting` compartilhado desabilita os dois botões durante a chamada.
- **FR-005**: E2E real (arquivo em memória) prova importação parcial com resumo visível e tarefa criada no board; suítes existentes verdes em regressão.
