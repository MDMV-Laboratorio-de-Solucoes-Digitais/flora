# Feature Specification: Notificação in-app de nova mensagem direta

**Feature Branch**: `feature/170-dm-notifications`
**Created**: 2026-12-07
**Status**: Draft
**Input**: lacuna verificada no fluxo de DM (sem notificação para o par).

## User Scenarios & Testing

### User Story 1 - O destinatário percebe uma nova DM (Priority: P1)

Como participante de uma DM, quero receber uma notificação in-app quando o par me envia uma mensagem, para perceber a conversa mesmo fora da tela de DMs.

**Why this priority**: canais notificam respostas; DMs só tinham contador de não lidas na sidebar.

**Independent Test**: contrato DB envia uma DM de Alice para Bob e verifica uma notificação não lida `DirectMessage` de Bob com `/dms`; a segunda mensagem não cria outra não lida; Alice não recebe; marcar lidas limpa e uma nova mensagem recria.

**Acceptance Scenarios**:

1. **Given** uma conversa Alice-Bob, **When** Alice envia uma mensagem, **Then** Bob tem 1 notificação `DirectMessage` não lida apontando para `/dms`.
2. **Given** uma não lida existente, **When** Alice envia outra, **Then** continua 1 (dedup por conversa).
3. **Given** a não lida, **When** Bob marca todas como lidas, **Then** a contagem zera; nova mensagem cria outra.
4. **Given** a mensagem de Alice, **Then** Alice não recebe notificação dela mesma.

### Edge Cases

- Falha ao notificar nunca falha o envio (best-effort, log).
- Conversa de outra org: a notificação usa a org da conversa.
- Notificação de DM sem `target_url` válido: a central cai no destino padrão seguro.

## Requirements

### Functional Requirements

- **FR-001**: o par recebe `DirectMessage` com `target_url = /dms` na org da conversa.
- **FR-002**: dedup por conversa enquanto não lida; best-effort.
- **FR-003**: o autor não é notificado.
- **FR-004**: label pt-BR e `/dms` como prefixo seguro no frontend.
- **FR-005**: CHECK do banco aceita `DirectMessage` preservando os tipos existentes.

### Non-goals

Push/e-mail, preferências, notificação em tempo real dedicada, anexo.

## Success Criteria

- **SC-001**: gates Rust verdes.
- **SC-002**: contrato DB novo verde em PG18.
- **SC-003**: gates frontend verdes.
- **SC-004**: gate autoritativo PASS (dms 23 / 124).
