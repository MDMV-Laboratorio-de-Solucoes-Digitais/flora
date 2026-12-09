# Feature Specification: 187 — soft-delete e restore de canais

**Feature Branch**: `feature/187-channel-soft-delete`
**Created**: 2026-12-09
**Status**: Draft
**Input**: follow-up nomeado no ciclo 185 (soft-delete de canal); assessment 187.

## User Scenarios & Testing

### US1 - Apagar canal preserva os dados (P1)

Como admin, apago um canal e ele some de todas as listas/leituras, mas
as linhas (canal e mensagens) permanecem no banco marcadas.

### US2 - Restaurar desfaz o delete (P1)

Como membro com channel:write (ou admin), restauro um canal apagado e
ele volta com as mensagens intactas.

**Acceptance Scenarios**:

1. Given canal com mensagens, when DELETE (admin), then 204; GET messages → 404; lista omite o canal; COUNT em channels/messages preservado com is_deleted=true/deleted_at preenchido.
2. Given canal apagado, when POST restore (channel:write), then 200; canal visível na lista; mensagens legíveis de novo.
3. Given canal não apagado, when restore, then 404.
4. Given Viewer, when DELETE/restore, then 403.
5. Given Member sem channel:delete, when DELETE, then 403 (inalterado do 185) — e o canal segue não-apagado.
6. Given canal apagado, when post_message via REST ou WS, then recusado como canal inexistente/inacessível (comportamento atual de não-encontrado).

## Requirements

- FR-001: migração adiciona `channels.is_deleted` (default false) + `deleted_at` + índice parcial, no padrão das demais tabelas.
- FR-002: modelo Channel expõe os campos; toda leitura (repo find/list, _in_tx) filtra não-apagados.
- FR-003: DELETE marca soft (is_deleted=true, deleted_at=now) na tx do tenant com o guard do 185; idempotência: já-apagado → 404.
- FR-004: `POST /channels/{id}/restore` com `channel:write|workspace:admin|org:admin` limpa a marca; não-apagado → 404.
- FR-005: contrato messaging prova soft-delete (preservação) + restore + matriz; floor sobe só se houver teste novo.

## Success Criteria

- Contratos messaging verdes em PG18 (migração aplicada do zero); suíte completa sem regressão; oracle consistente com o floor final.
