# Feature Specification: 186 — fonte única das listas de permissão

**Feature Branch**: `refactor/186-permission-policy`
**Created**: 2026-12-09
**Status**: Draft
**Input**: drift risk registrado nas ACRs dos ciclos 181/184/185; assessment 186.

## User Scenarios & Testing

### US1 - Uma lista, um lugar (P2)

Como mantenedor, altero uma lista de permissão num único lugar e todas
as superfícies (canais, DMs, WS, arquivos, tarefas, notas) a veem.

### US2 - Board não oferece atribuição a quem não pode atribuir (P2)

Como usuário só com `task:write` (sem `task:assign`), não vejo o select
de responsável no board (o servidor negaria a troca para outro usuário).

**Acceptance Scenarios**:

1. Given qualquer mutação existente, when executada após o refactor, then mesmo status de antes (suíte completa verde sem alteração de expectativas).
2. Given `grep` pelas constantes, then exatamente uma definição por lista em `flora-core`.
3. Given usuário sem task:assign/admin, when abre o board, then sem select de responsável; com task:assign, visível como antes.

## Requirements

- FR-001: `Permission::ALL` em flora-core (27, ordem do enum) substitui a cópia local de rbac.rs; `/roles/me` expande igual.
- FR-002: slices nomeadas em `models::role::policy` para cada lista hoje duplicada (task write/delete/assign, channel write/delete, message write/edit/delete, note write/delete, file write/delete); DM/WS usam os mesmos slices de message/file.
- FR-003: rotas importam as constantes; nenhum guard muda de posição/semântica/ordem.
- FR-004: board oculta o select de responsável sem `task:assign|workspace:admin|org:admin` (backend segue autoritativo; auto-atribuição continua write-level no servidor).
- FR-005: nenhum floor muda (nenhum teste novo no gate); suíte DB completa verde como prova de equivalência.

## Success Criteria

- 13 módulos de contrato verdes em PG18; grep prova definição única; frontend check/lint/Vitest verdes.
