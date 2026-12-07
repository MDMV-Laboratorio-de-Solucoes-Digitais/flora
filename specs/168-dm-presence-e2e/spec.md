# Feature Specification: Presença em DM — e2e determinístico

**Feature Branch**: `feature/168-dm-presence-e2e`
**Created**: 2026-12-07
**Status**: Draft
**Input**: flake de presença no `seed-flow.e2e.ts` (follow-up do ciclo 167).

## User Scenarios & Testing

### User Story 1 - O teste de presença não perde o evento por corrida (Priority: P1)

Como desenvolvedor/CI, quero que o passo de presença do `seed-flow.e2e.ts` espere o WebSocket de Alice abrir antes de fechar o contexto de Bob, para que a asserção ao vivo `Offline` não falhe de forma intermitente.

**Why this priority**: o flake já produziu um FAILURE advisory em um run e SUCCESS em outro no mesmo head; ele esconde regressões reais de presença.

**Independent Test**: rodar `seed-flow.e2e.ts` em uma stack PostgreSQL 18 descartável e ver o passo de presença passar sem aumentar timeouts nem adicionar retries.

**Acceptance Scenarios**:

1. **Given** Alice recarregou `/dms` e Bob está online, **When** o teste aguarda o catchup do WS, **Then** o socket de Alice está aberto antes de Bob fechar.
2. **Given** o socket aberto, **When** Bob fecha o contexto, **Then** Alice mostra `Offline` ao vivo dentro de 15s.
3. **Given** o socket ainda não abriu, **When** o catchup não chega em 15s, **Then** o teste falha com diagnóstico de socket, não de evento perdido.

### Edge Cases

- Catchup sem mensagens novas: o cursor `after` ainda é enviado quando existe a última mensagem; a conversa do teste tem mensagens.
- Múltiplas DMs: o catchup é por DM subscrita; a asserção é da conversa selecionada.
- Sem retries: o `jti` injetado é one-shot (`playwright.config.ts`).

## Requirements

### Functional Requirements

- **FR-001**: aguardar `GET /api/v1/dms/{id}/messages` com cursor `after` antes de `bobContext.close()`.
- **FR-002**: manter a asserção `Offline` ao vivo, com timeout de 15s, sem reload.
- **FR-003**: não alterar produto, gates, timeouts de produção ou retries do Playwright.

### Non-goals

Mudanças no `PresenceTracker`, no hub ou no resync do produto; polling; retries.

## Success Criteria

- **SC-001**: gates frontend (`check`, `lint`, unit server) verdes.
- **SC-002**: `seed-flow.e2e.ts` PASS em PG18 descartável local.
- **SC-003**: `e2e-browser` remoto SUCCESS nos dois eventos do PR.
