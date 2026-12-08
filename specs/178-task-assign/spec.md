# Feature Specification: 178 — enforcement de `task:assign`

**Feature Branch**: `feature/178-task-assign`
**Created**: 2026-12-08
**Status**: Draft
**Input**: follow-up registrado no converge do ciclo 177; assessment 178.

## User Scenarios & Testing

### User Story 1 - Só quem tem permissão de atribuição atribui (P1)

Como administrador, quero que atribuir uma tarefa a outra pessoa exija
`task:assign` (ou papel admin), mesmo que o usuário tenha `task:write`.

**Acceptance Scenarios**:

1. Given usuário com `task:write` sem `task:assign`, when cria tarefa com
  `assignee_id` de outro usuário, then 403.
2. Given o mesmo usuário, when cria tarefa sem responsável ou para si,
  then 201.
3. Given usuário com `task:write`+`task:assign`, when cria tarefa atribuída
  e quando altera o responsável via PATCH, then sucesso.
4. Given usuário só com `task:write`, when desatribui (PATCH null),
  then 200; when reatribui para outro, then 403.
5. Given Owner/Admin, when atribui, then sucesso (bypass admin).

## Requirements

- FR-001: create/update de tarefas exigem `task:assign|workspace:admin|org:admin`
  somente nas transições de atribuição descritas (self-assign e unassign
  ficam no nível de escrita do ciclo 177).
- FR-002: papel Member ganha a permissão nos dois sites de criação
  (`org.rs` canônico, `dev-seed.sql` legado) para não quebrar fluxos válidos.
- FR-003: contrato DB novo prova a matriz; fixture Member de
  `notifications` ganha `task:assign`; floor tasks 12->13 (total 132).

## Success Criteria

- Contratos tasks/notifications verdes em PG18 local e no CI do PR.
- `check_gate_integrity.py` PASS com floors atualizados.
