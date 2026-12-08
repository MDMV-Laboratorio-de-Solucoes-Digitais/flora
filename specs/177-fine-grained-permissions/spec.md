# Feature Specification: 177 — enforcement de permissões finas (tarefas e notas)

**Feature Branch**: `feature/177-fine-grained-permissions`
**Created**: 2026-12-08
**Status**: Draft
**Input**: item P1 "permissões finas/compartilhamento" (OBJETIVO/ROADMAP); assessment 177.

## User Scenarios & Testing

### User Story 1 - Papel somente-leitura não escreve (P1)

Como administrador da organização, quero que um usuário com papel Viewer
(sem `task:write`/`workspace:write`) receba 403 ao criar/editar tarefas e
notas e ao importar CSV, em vez de escrever só por ser membro.

**Independent Test**: contrato DB com dois usuários na mesma org — Admin
com `*` continua criando; Viewer recebe 403 (superfície HTTP 403) em
POST/PATCH tasks, POST/PATCH/DELETE notes, DELETE task e import CSV.

### User Story 2 - Member mantém o fluxo normal de escrita (P1)

Como membro padrão (TaskWrite/WorkspaceWrite no seed), continuo criando e
editando tarefas/notas; exclusão exige permissão de delete ou admin.

**Acceptance Scenarios**:

1. Given usuário Member, when cria tarefa/nota, then 201.
2. Given usuário Member, when deleta tarefa/nota, then 403.
3. Given usuário Viewer, when lê listas/detalhes, then 200 (membership).
4. Given usuário sem membership, then comportamento atual inalterado.

## Requirements

- FR-001: helper compartilhado em `tenant.rs` resolve o papel do chamador
  dentro da transação tenant (membership → role) e nega (403) quando
  nenhuma permissão da lista casa; fail closed sem papel.
- FR-002: tasks POST/PATCH/import exigem `task:write|workspace:admin|org:admin`;
  DELETE exige `task:delete|workspace:admin|org:admin`.
- FR-003: notes POST/PATCH exigem `workspace:write|workspace:admin|org:admin`;
  DELETE exige `workspace:admin|org:admin`.
- FR-004: leituras e export CSV inalterados.
- FR-005: contratos DB novos provam 403 para Viewer e sucesso para
  Admin/Member conforme a política; floors do gate sobem na mesma medida.

## Success Criteria

- Contratos `tasks`/`notes` verdes local (PG18) e no CI do PR.
- `check_gate_integrity.py` PASS com floors atualizados.
- Nenhum check required novo; nenhum relaxamento de gate.
