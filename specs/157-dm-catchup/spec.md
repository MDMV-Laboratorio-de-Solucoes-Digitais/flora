# Feature Specification: Catch-up incremental de DMs

**Feature Branch**: `feature/157-dm-catchup`
**Created**: 2026-12-04
**Status**: Implemented (local gates pending)
**Input**: Recuperar mensagens diretas perdidas por lag/reconexão sem reload, via cursor `after` no REST e sync no `open` do WebSocket.

## User Scenarios & Testing

### US1 - Reconectar e receber perdidas (P1)
Como participante, quero que ao reconectar a conversa aberta busque mensagens posteriores ao último id, para não perder conteúdo.

**Independent Test**: contrato existente `after=<id>` retorna só a segunda; unit do cliente garante fetch no open; e2e existente permanece.

**Acceptance**:
1. `after` válido retorna 200 com mensagens `id > after` em ordem.
2. `after` inválido retorna 422.
3. No `open`, listener de catch-up é invocado por assinatura; página faz merge sem duplicar.
4. Sem assinatura/selected, nada é buscado.

### US2 - Não regredir REST/canais (P2)
Listagem sem `after`, DTO, status e canais inalterados.

### Edge Cases
- `after` nulo = listagem normal.
- UUIDv7 monotônico; empate por `id`.
- Fetch best-effort; falha não bloqueia.
- Reconexão múltipla: listeners re-invocados; merge idempotente.

## Requirements
- **FR-001** `after: Option<Uuid>` no query e `list_messages_after_in_tx`.
- **FR-002** handler escolhe variante; 422 para UUID inválido.
- **FR-003** `WsClient.onDmCatchup` + invocação no open.
- **FR-004** página busca após último id e merge com `mergeDmMessages`.
- **FR-005** sem migration/dependência; contrato existente cobre after; e2e permanece.

## Success Criteria
- SC-001 after retorna só posteriores; SC-002 open dispara fetch e merge idempotente; SC-003 gates verdes; zero schema.

## Assumptions
- Single-node hub; REST autoritativo; UUIDv7 ordena por criação.

## Non-Goals
- Multi-instância, catch-up cross-device, presença, push.