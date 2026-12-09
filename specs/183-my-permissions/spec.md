# Feature Specification: 183 — permissões do usuário expostas à UI

**Feature Branch**: `feature/183-my-permissions`
**Created**: 2026-12-09
**Status**: Draft
**Input**: follow-up nomeado nos ciclos 177/178/181/182; assessment 183.

## User Scenarios & Testing

### US1 - Viewer não vê ações de escrita (P1)

Como membro somente-leitura, não vejo criar tarefa/nota/canal, composer
de mensagem, upload, editar/apagar — apenas leitura.

### US2 - Member/Admin veem o fluxo como hoje (P1)

Como membro com as permissões de escrita, vejo todas as ações atuais.

**Acceptance Scenarios**:

1. Given sessão Viewer, when abre /tasks, then sem botão de criar/editar/apagar/importar.
2. Given sessão Member, when abre /tasks, then ações visíveis.
3. Given troca de organização, when o contexto muda, then permissões recarregam (sem vazamento entre orgs).
4. Given endpoint /roles/me sem membership, then 403.
5. Given papel com nomes legados do seed, when lê /roles/me, then recebe nomes canônicos.
6. Given papel `*`, when lê /roles/me, then recebe o conjunto canônico completo.
7. Given membro sem `org:read`, when lê /roles/me, then 200 com as próprias permissões (guarda é membership, não org-read).

## Requirements

- FR-001: `GET /api/v1/roles/me` retorna `{role_id, role_name, permissions[]}`
  do papel do chamador na org da sessão, canonicalizado via enum
  `Permission` (wildcard expande; legado mapeia; desconhecido é descartado).
- FR-002: endpoint exige membership válida na org (sem exigir org:read);
  nunca expõe papéis de terceiros.
- FR-003: frontend carrega as permissões na sessão (`PermissionStore`),
  limpa em logout/troca de org, e expõe `hasPermission(canonical)`
  (aceita `*` e aliases legados como defesa).
- FR-004: affordances de escrita ocultas sem a permissão: tarefas
  (criar/editar/apagar/importar CSV), notas (criar/editar/apagar),
  canais (criar + composer), arquivos (upload). Leituras intactas.
- FR-005: contrato DB novo prova FR-001/FR-002; floor rbac 6->7 (total 136);
  testes unitários do helper de permissões no frontend.

## Success Criteria

- Contrato rbac verde em PG18 local e no CI do PR; `check`/Vitest server
  verdes; build do frontend verde no required.
