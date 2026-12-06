# Feature Specification: Resync de presença em DM após reconexão do WS

**Feature Branch**: `feature/167-dm-presence-resync`
**Created**: 2026-12-06
**Status**: Draft
**Input**: Presença stale após reconnect (evento WS best-effort sem replay).

## User Scenarios & Testing

### User Story 1 - Presença correta após reconexão (Priority: P1)

Como usuária de DM, depois de uma reconexão do websocket (reload, blip de rede), quero ver o estado Online/Offline do par correto sem precisar trocar de conversa.

**Why this priority**: o evento de presença é best-effort, sem replay; sem resync o estado fica errado indefinidamente.

**Independent Test**: seed-flow e2e (passo de presença após reload) passa; com o evento perdido simulado, o catchup do WS dispara `GET /dms/{id}/presence` e corrige o header.

**Acceptance Scenarios**:

1. **Given** DM selecionada e WS reconectando, **When** o socket abre (catchup dispara para as DMs subscritas), **Then** a presença da conversa selecionada é refeita via REST.
2. **Given** o par fica offline enquanto o WS estava caído, **When** reconecta, **Then** o header mostra Offline sem interação.
3. **Given** erro do endpoint de presença, **When** o resync roda, **Then** é best-effort (sem crash; eventos em tempo real seguem valendo).

### Edge Cases

- Conversa não selecionada: `refreshPresence` já ignora (guarda por `selectedConversationId`).
- Múltiplas DMs subscritas: apenas a selecionada consulta (guarda interna), sem N requests.
- Reconexões repetidas: catchup roda por DM subscrita; requisição limitada à selecionada.

## Requirements

### Functional Requirements

- **FR-001**: Ao receber `onDmCatchup` (emitido no `open` do WS para cada DM subscrita), o app MUST ressincronizar a presença da conversa selecionada via `getDmPresence`.
- **FR-002**: O resync MUST ser best-effort (falha silenciosa já existente em `refreshPresence`) e MUST NOT alterar o fluxo de catchup de mensagens.
- **FR-003**: Nenhum comportamento de presença em tempo real (evento `PresenceChanged`) pode ser removido ou enfraquecido.

### Non-goals

Polling periódico de presença, retry próprio do resync, mudanças no tracker do servidor, mudanças no e2e.

## Success Criteria

- **SC-001**: gates frontend (`check`, `lint`, unit server) verdes.
- **SC-002**: seed-flow local PASS (inclui o passo de presença pós-reload).
- **SC-003**: `e2e-browser` remoto SUCCESS nos dois eventos do PR.
