# Feature Specification: Realtime de edição e exclusão de DMs

**Feature Branch**: `feature/155-dm-realtime-edit-delete`
**Created**: 2026-12-04
**Status**: Implemented (local gates pending)
**Input**: Aplicar ao vivo edições e exclusões de mensagens diretas na conversa aberta, reutilizando o hub/WS do ciclo 154, sem migration.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ver edição do par ao vivo (Priority: P1)

Como participante com `/dms` aberto, quero ver o conteúdo atualizado e o selo “editada” quando o par edita, sem recarregar.

**Independent Test**: Bob envia e edita uma mensagem; Alice vê o texto novo e `chat.edited` no mesmo artigo.

**Acceptance Scenarios**:

1. **Given** Alice assina a conversa e Bob edita uma mensagem, **When** o PATCH responde 200, **Then** Alice recebe `DirectMessageUpdated` e o artigo mostra o novo conteúdo.
2. **Given** a edição é da mensagem mais recente, **When** o evento chega, **Then** o preview da conversa e o horário refletem `updatedAt`.
3. **Given** o evento é repetido, **When** aplicado, **Then** não há duplicação (upsert por id).
4. **Given** Alice não é participante, **When** tenta assinar, **Then** recebe `FORBIDDEN` (comportamento do 154 preservado).

### User Story 2 - Ver exclusão do par ao vivo (Priority: P1)

Como participante, quero que a mensagem do par desapareça quando ele exclui, com o preview recalculado.

**Independent Test**: Bob exclui a mensagem realtime; Alice vê contagem 0 e `dms.noMessages` sem reload.

**Acceptance Scenarios**:

1. **Given** Alice tem uma mensagem de Bob, **When** Bob exclui, **Then** o artigo some.
2. **Given** restam mensagens, **When** a exclusão chega, **Then** o preview passa a ser a última remanescente.
3. **Given** não restam mensagens, **When** a exclusão chega, **Then** o estado vazio aparece.
4. **Given** evento de outra conversa, **When** chega, **Then** é ignorado.

### User Story 3 - Não regredir REST/canais (Priority: P2)

Como usuário, quero que PATCH/DELETE REST e o chat de canais continuem iguais, inclusive sem assinantes.

**Independent Test**: PATCH 200/DELETE 204 sem socket; canais verdes; e2e existente passa.

### Edge Cases

- Publicação somente após commit; falha best-effort não altera status.
- Update mantém `createdAt` para o selo “editada”; `updatedAt` muda.
- Delete usa `id` + `conversation_id`; preview recalcula do zero quando vazio.
- Evento de update/delete não entra no `messageStore` de canais.
- Reconexão não refaz REST (limitação do 154); recarga recupera.

## Requirements *(mandatory)*

- **FR-001 — Eventos**: adicionar `DirectMessageUpdated`/`DirectMessageDeleted` com `conversation_id` e `DmMessageEventPayload`.
- **FR-002 — WS**: `WsServerMessage` expõe os dois; `forward_hub_event` os entrega só a assinantes DM da conversa; canais ignoram.
- **FR-003 — REST**: PATCH publica update com metadados da resposta; DELETE publica delete com a linha encontrada; ambos após commit, best-effort, status/DTO inalterados.
- **FR-004 — Cliente**: listeners de update/delete; update upsert por id e preserva `createdAt`; delete remove e recalcula preview; sem canal.
- **FR-005 — Página**: efeito registra listeners; update mostra badge “editada”; delete atualiza lista/preview; sem reload.
- **FR-006 — Testes**: unit de serialização/dispatch; e2e Bob edita e exclui com Alice observando; sem migration/dependência.

## Success Criteria

- **SC-001**: Alice vê edição e exclusão sem reload, com badge e preview corretos.
- **SC-002**: PATCH/DELETE REST sem assinantes não falham; canais inalterados.
- **SC-003**: gates locais e e2e de dois usuários passam; zero migration/dependência.

## Assumptions

- Single-node hub; multi-instância é non-goal.
- Evento perdido exige recarga; REST é autoritativo.

## Non-Goals

- Presença, “digitando…”, histórico, catch-up incremental, grupos, anexos, push.