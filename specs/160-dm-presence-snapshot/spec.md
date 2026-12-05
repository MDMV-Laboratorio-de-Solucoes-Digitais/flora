# Feature Specification: Snapshot de presença em DM

**Feature Branch**: `feature/160-dm-presence-snapshot`
**Created**: 2026-12-05
**Status**: Implemented (local gates pending)
**Input**: Ao abrir uma conversa DM, mostrar presença Online/Offline atual do par por snapshot REST (não só por evento edge de transição).

## User Scenarios

### US1 - Ver presença ao abrir conversa (P1)
Alice abre uma DM com Bob que já está online; o header mostra Online imediatamente via snapshot.

**Independent Test**: Bob conectado; Alice navega/abre a conversa; header exibe Online sem aguardar transição.

### US2 - Não regredir transições realtime (P2)
Eventos `PresenceChanged` continuam atualizando o header (Offline ao fechar socket).

### Edge Cases
- Bob offline: snapshot retorna `online=false` e header mostra Offline.
- Usuário não participante: endpoint retorna 403.
- Conversa inexistente/cross-org: 404/403 conforme guardas existentes.
- Falha no snapshot: UI mantém estado best-effort (evento realtime ainda pode atualizar).

## Requirements
- FR-001 `PresenceTracker::is_online(user)` (in-process, best-effort).
- FR-002 `GET /api/v1/dms/{conversation_id}/presence` autenticado, tenant-scoped, participant-guarded; retorna `{user_id, online}`.
- FR-003 Frontend busca snapshot ao selecionar conversa e atualiza header somente se seleção ainda ativa.
- FR-004 Teste de contrato DB cobre online/offline + non-participant forbidden.
- FR-005 E2E prova snapshot ao sair/voltar para `/dms` com par já conectado; sem schema/dependência.

## Success Criteria
- SC-001 Snapshot mostra Online ao abrir conversa com par já conectado.
- SC-002 Transição Offline realtime segue funcionando.
- SC-003 Gates locais/CI verdes; zero migration.

## Assumptions
- Single-node, presença efêmera; REST autoritativo para snapshot.

## Non-Goals
- Persistência, multi-instância, status custom, digitação.
