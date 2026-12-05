# Feature Specification: Presença em DMs

**Feature Branch**: `feature/159-dm-presence`
**Created**: 2026-12-04
**Status**: Implemented (local gates pending)
**Input**: Indicador Online/Offline do par na conversa aberta, best-effort, sem migration.

## User Scenarios

### US1 - Ver presença do par (P1)
Alice com conversa aberta vê Online quando Bob conecta e Offline quando Bob fecha.

**Independent Test**: Bob context abre; Alice header Online; fecha; Offline.

### US2 - Não regredir canais/DMs (P2)
Presença no alvo Organization não altera eventos de canal/conversa; REST inalterado.

### Edge Cases
- Múltiplos sockets do mesmo usuário: Online só no 0->1, Offline no 1->0.
- Cross-org: evento filtrado.
- Sem assinatura: presença chega a todos os sockets da org.
- Sessão revogada: close publica Offline.

## Requirements
- FR-001 PresenceTracker enter/leave.
- FR-002 HubTarget::Organization + PresenceChanged.
- FR-003 WS PresenceChanged + forward.
- FR-004 AppState presence.
- FR-005 Frontend listener + header Online/Offline + i18n.
- FR-006 E2E Alice/Bob; sem schema.

## Success Criteria
- SC-001 Online/Offline sem reload; SC-002 canais/DMs unaffected; SC-003 gates verdes; zero schema.

## Assumptions
- Single-node; presença efêmera; REST autoritativo.

## Non-Goals
- Persistência, multi-instância, status custom, digitação.