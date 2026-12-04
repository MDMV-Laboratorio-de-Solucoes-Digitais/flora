# Feature Specification: Realtime de mensagens diretas

**Feature Branch**: `feature/154-dm-realtime`
**Created**: 2026-12-04
**Status**: Implemented (local gates pending)
**Input**: Entregar novas mensagens 1:1 ao socket da conversa aberta, reutilizando o hub e o WebSocket existentes, com REST autoritativo, sem migration nem dependência nova.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Receber uma DM sem recarregar (Priority: P1)

Como membro com `/dms` aberto na conversa com um par, quero ver a mensagem que o par acabou de enviar aparecer na conversa, para conversar em tempo real sem recarregar a página.

**Why this priority**: é o valor central; hoje só uma recarga ou nova navegação revela a mensagem.

**Independent Test**: Alice autenticada abre a conversa com Bob; Bob, em outro contexto autenticado, envia uma mensagem. A mensagem aparece em `article[data-message-id]` na página de Alice sem reload, com autor e conteúdo corretos.

**Acceptance Scenarios**:

1. **Given** Alice assina a conversa com Bob e Bob envia uma DM, **When** o REST responde 201, **Then** Alice recebe `NewDirectMessage` e a mensagem aparece na conversa aberta.
2. **Given** a conversa de Alice está vazia, **When** a mensagem de Bob chega, **Then** o estado vazio é substituído por uma única linha e o painel rola para o fim.
3. **Given** Alice recebe a mensagem do par enquanto a conversa está aberta, **When** o evento é aplicado, **Then** o preview da lista e o total de não lidas ficam coerentes e a conversa é marcada como lida.
4. **Given** o mesmo evento chega ao remetente ou é repetido, **When** a página aplica, **Then** a linha não é duplicada (`id` é a chave).

### User Story 2 - Assinatura restrita a participantes e à organização (Priority: P1)

Como membro de uma organização, quero que só eu, participante da conversa, possa assinar seus eventos, para que mensagens de outra conversa ou de outro tenant não cheguem ao meu socket.

**Why this priority**: sem escopo, o realtime vazaria conteúdo privado.

**Independent Test**: um socket tenta `SubscribeDm` em conversa da qual não participa e recebe `FORBIDDEN`, sem entrar no conjunto; eventos de outra organização são descartados no encaminhamento.

**Acceptance Scenarios**:

1. **Given** o usuário é participante da conversa na organização da sessão, **When** envia `SubscribeDm`, **Then** recebe `DmSubscribed` e passa a receber eventos daquela conversa.
2. **Given** o usuário não é participante, **When** envia `SubscribeDm`, **Then** recebe `Error { code: "FORBIDDEN" }` e nenhum evento da conversa.
3. **Given** um envelope de DM de outra organização, **When** o socket avalia, **Then** o evento é ignorado.
4. **Given** o usuário assina uma conversa e depois `UnsubscribeDm`, **When** chega um evento, **Then** ele não é encaminhado.

### User Story 3 - Não regredir canais nem REST (Priority: P2)

Como usuário de canais, quero que o novo caminho de DM não altere a assinatura, o fanout ou as mensagens de canal, e que o envio REST de DM continue funcionando mesmo sem assinantes.

**Why this priority**: o hub é compartilhado; uma regressão afetaria todo o chat.

**Independent Test**: os testes existentes de canal e de DM continuam verdes; um POST de DM sem socket aberto responde 201 e persiste.

**Acceptance Scenarios**:

1. **Given** um evento de canal, **When** um socket assinante recebe, **Then** o formato e o roteamento para `messageStore` continuam iguais.
2. **Given** nenhum socket assinante, **When** uma DM é enviada, **Then** o 201 e a persistência não dependem da publicação.
3. **Given** uma falha de publicação no hub, **When** a DM foi commitada, **Then** a resposta REST não falha.

### Edge Cases

- Publicação antes/depois do commit: MUST ocorrer somente depois do commit.
- Sem assinantes: `broadcast::Sender::send` retorna erro e é ignorado.
- Socket não aberto ao assinar: a assinatura é lembrada e reenviada no `open`.
- Troca de conversa: desassina a anterior e assina a nova; evento antigo não pode aparecer na conversa nova.
- Mensagem do próprio usuário: pode chegar pelo hub; deduplicar e não marcar como não lida.
- Reconexão: assinaturas de DM são reenviadas; REST da conversa é a recuperação de eventos perdidos.
- Sessão revogada: a revalidação existente a cada 30 s continua valendo para o socket.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001 — Alvo de hub**: `HubEnvelope` MUST distinguir `Channel(Uuid)` e `Conversation(Uuid)`; `HubEnvelope::new` MUST continuar criando alvo de canal e um construtor `for_conversation` MUST criar alvo de DM. Nenhum evento de canal pode ser roteado para assinantes de DM nem o inverso.
- **FR-002 — Evento e payload**: a entrega MUST adicionar `RealtimeEvent::NewDirectMessage { conversation_id, message }` e `DmMessageEventPayload` com `id`, `conversation_id`, `sender_id`, `sender_name`, `sender_avatar_url`, `content`, `created_at`, `updated_at`, serializável e deserializável.
- **FR-003 — Protocolo WS**: `WsClientMessage` MUST aceitar `SubscribeDm`/`UnsubscribeDm`; `WsServerMessage` MUST expor `DmSubscribed`, `DmUnsubscribed` e `NewDirectMessage`. A assinatura MUST validar `PgDmRepository::find_for_participant_in_tx` na organização da sessão e rejeitar não participantes com `FORBIDDEN`.
- **FR-004 — Publicação REST**: `POST /api/v1/dms/{conversation_id}/messages` MUST publicar o evento best-effort depois do commit, usando os mesmos dados da resposta; ausência de assinantes ou falha de publicação MUST NOT alterar o 201 nem a persistência.
- **FR-005 — Cliente WS**: `WsClient` MUST manter assinaturas de DM, reenviá-las no `open`, expor `onDmMessage` com cleanup e NUNCA escrever eventos de DM no `messageStore` de canais.
- **FR-006 — Página `/dms`**: a página MUST assinar a conversa selecionada, desassinar a anterior, aplicar evento por `id` sem duplicar, atualizar preview/tempo, marcar leitura quando a mensagem é do par e manter a conversa rolada ao fim; falha de leitura continua não fatal.
- **FR-007 — Sem migration/dependência**: a entrega MUST NOT criar migration, tabela, coluna, índice, variável de ambiente ou dependência; nenhum piso de contrato muda.
- **FR-008 — Teste dois usuários**: o e2e MUST autenticar Alice e Bob em contextos separados; Bob envia uma DM com Alice em `/dms`; a mensagem MUST aparecer para Alice sem reload. A infraestrutura de seed/mint de Bob MUST ser idempotente e restrita a desenvolvimento (`dev-mint`).

### Key Entities

- **Assinatura de DM**: `(socket, conversation_id)` validada por participante + organização, com vida até unsubscribe/desconexão.
- **Evento de DM**: envelope com organização, alvo de conversa e payload canônico da mensagem persistida.
- **Mensagem direta**: linha `dm_messages` já existente; o evento carrega os mesmos campos da resposta REST.

## Success Criteria *(mandatory)*

- **SC-001**: Alice vê a DM de Bob na conversa aberta em menos de 2 s após o 201, sem reload, com uma única linha por `id`.
- **SC-002**: `SubscribeDm` de não participante retorna `FORBIDDEN`; eventos de outra organização/conversa não são entregues.
- **SC-003**: canais, REST de DM, edição, exclusão, selo por conversa e total continuam verdes; nenhum teste de canal muda de comportamento.
- **SC-004**: zero migration/dependência; cargo check/clippy, frontend check/lint/unit/build e o e2e de dois usuários passam.

## Assumptions

- Operação single-node, como o hub atual; múltiplas instâncias exigiriam pub/sub externo (Valkey) e estão fora deste ciclo.
- O socket de Bob não precisa estar assinante para publicar; a publicação é do handler REST.
- Um evento perdido é recuperado ao recarregar/listar a conversa; não há buffer por conversa neste ciclo.

## Non-Goals

- Edição/exclusão em tempo real, presença, “digitando…”, notificação de sistema, som, push/e-mail.
- Assinar todas as conversas para empurrar o selo total; DMs em grupo, anexos, threads, paginação.
- Alterar schema, RBAC, autorização de canais ou o provider de CI.
