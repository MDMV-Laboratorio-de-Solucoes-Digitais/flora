# Feature Specification: Contagem de não lidos em DMs

**Feature Branch**: `151-dm-unread`
**Created**: 2026-12-03
**Status**: Planned (artefatos de planejamento; implementação pendente)
**Input**: Expor `unread_count` por conversa em `GET /api/v1/dms`, contando somente mensagens do par após a última leitura do ator, e permitir marcar a conversa como lida com `POST /api/v1/dms/{conversation_id}/read` (`204`), com migration aditiva e selo na UI.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ver quais conversas têm mensagens novas (Priority: P1)

Como participante de DMs, quero ver na lista quantas mensagens do par chegaram desde a minha última leitura, para saber quais conversas abrir primeiro sem comparar históricos.

**Why this priority**: é o valor central — hoje todas as conversas parecem iguais na lista.

**Independent Test**: com Alice autenticada, Bob envia duas mensagens; carregar `/dms` e verificar `unread_count = 2` na conversa com Bob; as mensagens de Alice não contam e uma conversa sem mensagens do par devolve `0`.

**Acceptance Scenarios**:

1. **Given** uma conversa Alice/Bob sem nenhuma leitura registrada, **When** Bob envia duas mensagens e Alice faz `GET /api/v1/dms`, **Then** a conversa retorna `unread_count = 2`.
2. **Given** a mesma conversa, **When** Alice envia uma mensagem e consulta a lista, **Then** a mensagem de Alice não incrementa o `unread_count` dela, e o `unread_count` de Bob passa a incluir a mensagem de Alice.
3. **Given** uma conversa recém-criada sem mensagens, **When** qualquer participante consulta a lista, **Then** o `unread_count` é `0`.
4. **Given** uma conversa em que `participant_*_last_read_at` é `NULL`, **When** o par já enviou mensagens, **Then** todas as mensagens do par contam como não lidas.

---

### User Story 2 - Marcar uma conversa como lida (Priority: P1)

Como participante de DMs, quero marcar uma conversa como lida ao abri-la, para que o selo de não lidas desapareça e a próxima consulta reflita que eu já vi as mensagens.

**Why this priority**: sem a marcação, a contagem nunca zera e o selo perde utilidade.

**Independent Test**: com Bob tendo enviado duas mensagens para Alice, Alice chama `POST /api/v1/dms/{id}/read`; a resposta é `204`, o `unread_count` de Alice vira `0`, o de Bob permanece inalterado e uma segunda chamada também responde `204`.

**Acceptance Scenarios**:

1. **Given** duas mensagens de Bob não lidas por Alice, **When** Alice faz `POST /api/v1/dms/{id}/read`, **Then** a resposta é `204` e a listagem de Alice retorna `unread_count = 0`.
2. **Given** a leitura de Alice registrada, **When** Bob consulta a própria lista, **Then** o `unread_count` de Bob não é afetado pela leitura de Alice.
3. **Given** a conversa já marcada como lida, **When** Alice repete o `POST /read`, **Then** a resposta continua `204` e nenhum dado além do instante de leitura é alterado.
4. **Given** uma nova mensagem de Bob depois da leitura de Alice, **When** Alice consulta a lista, **Then** `unread_count = 1`.

---

### User Story 3 - Impedir leitura de conversa alheia ou de outra organização (Priority: P1)

Como membro da organização, não devo conseguir marcar como lida uma conversa da qual não participo, nem atingir uma conversa de outra organização.

**Why this priority**: sem essa guarda, a rota viraria um oráculo de existência de conversas e um caminho de escrita fora do escopo do ator.

**Independent Test**: com Alice/Bob em uma conversa e Carol na mesma organização fora dela, Carol recebe `403`; com uma conversa de outra organização ou um UUID inexistente, a resposta é `404`; em ambos os casos nenhuma coluna de leitura muda.

**Acceptance Scenarios**:

1. **Given** uma conversa Alice/Bob na organização Acme, **When** Carol (Acme, não participante) faz `POST /read`, **Then** recebe `403` e as colunas de leitura permanecem nulas.
2. **Given** uma conversa de outra organização, **When** Alice usa o `conversation_id` dela, **Then** recebe `404`.
3. **Given** um `conversation_id` inexistente, **When** Alice faz `POST /read`, **Then** recebe `404`.
4. **Given** um `GET /api/v1/dms`, **When** o ator não participa de uma conversa, **Then** ela não aparece na lista dele.

---

### Edge Cases

- **Mensagens do próprio ator**: MUST NOT contar como não lidas em nenhuma circunstância.
- **`last_read_at` nulo**: MUST contar todas as mensagens do par na conversa (não zero); conversa sem mensagens do par MUST devolver `0`.
- **Marcação idempotente**: repetir `POST /read` MUST responder `204`, atualizar apenas o instante de leitura do ator e não falhar.
- **Isolamento do ator**: a leitura de Alice MUST NOT alterar a coluna de Bob, e vice-versa; a contagem de cada um é independente.
- **Cross-org / conversa inexistente**: MUST ser `404`; não-participante da mesma organização MUST ser `403`. A ordem é lookup por `(organization_id, id)` → participação.
- **Conversa com zero mensagens**: `unread_count` MUST ser `0` para ambos os participantes.
- **Sem realtime**: a contagem não é empurrada; ela é atualizada em `GET /dms` e zerada pela abertura explícita/`POST /read`.
- **Mensagem do par e leitura no mesmo instante**: a marcação usa `clock_timestamp()`; mensagens com `created_at` posterior à leitura contam, as anteriores não.
- **Auto-seleção no carregamento**: `refresh` carrega a primeira conversa sem marcar leitura; o selo permanece observável até um clique explícito.
- **Clique na conversa já selecionada**: MUST marcar como lida mesmo com o id já selecionado, para o selo poder ser zerado sem trocar de thread.
- **Migração/backfill**: linhas existentes MUST receber `NOW()`; conversas novas MUST nascer com `NULL`, significando "nada lido ainda".

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001 — Schema de leitura**: a entrega MUST criar `flora-core/src/migrations/sql/20261204000001_dm_read_state.sql` adicionando `participant_a_last_read_at` e `participant_b_last_read_at` (`TIMESTAMPTZ` nulos) a `dm_conversations` e preenchendo as linhas existentes com `NOW()`. Conversas novas MUST permanecer com ambos `NULL`. Nenhuma outra coluna, tabela ou política de RLS MUST ser alterada.
- **FR-002 — `unread_count` na listagem**: `GET /api/v1/dms` MUST incluir `unread_count` (inteiro `>= 0`) em cada item de `conversations`. A contagem MUST considerar apenas `dm_messages` com `sender_id` igual ao par da conversa, `organization_id` da conversa e `created_at` posterior ao `last_read_at` do ator; quando o `last_read_at` do ator for `NULL`, todas as mensagens do par MUST contar.
- **FR-003 — Marcar como lida**: `POST /api/v1/dms/{conversation_id}/read` MUST marcar somente o ator como lido, atualizando a coluna `participant_a_last_read_at` ou `participant_b_last_read_at` correspondente com `clock_timestamp()`, e MUST responder `204` sem corpo. A operação MUST ser idempotente: repetições respondem `204` e não afetam o outro participante.
- **FR-004 — Autorização da leitura**: a rota `read` MUST primeiro buscar a conversa por `(organization_id, id)`; ausência (incluindo conversa de outra organização) MUST responder `404`; em seguida, se o ator não for `participant_a` nem `participant_b`, MUST responder `403`. Nenhuma rejeição pode atualizar colunas de leitura.
- **FR-005 — UI de não lidas e marcação ao abrir**: na lista de `/dms`, uma conversa com `unread_count > 0` MUST exibir um selo com a contagem e rótulo acessível. Ao abrir explicitamente uma conversa (`selectConversation`, inclusive clique no id já selecionado, e `openConversation`), o cliente MUST chamar `markDmRead` e zerar o selo localmente apenas após o `204`; `refresh` MUST NOT marcar leitura na auto-seleção. Falha de `markDmRead` MUST ser não fatal e não pode impedir a exibição das mensagens.
- **FR-006 — Contratos DB, pisos e e2e**: a entrega MUST adicionar 6 contratos de banco ignorados cobrindo contagem de mensagens do par, `NULL`/conversa vazia, leitura só do ator + idempotência, nova mensagem após leitura, `403` de não-participante e `404` cross-org/inexistente; atualizar o piso `dms` de 11 para 17 e o total de 112 para 118 em `.github/workflows/rust.yml`, `scripts/ci/check_gate_integrity.py` e `AGENTS.md`; e MUST estender o e2e para inserir uma mensagem do Bob por SQL, observar o selo `1`, clicar na conversa, verificar o selo ausente e confirmar persistência após reload. Nenhum realtime, anexo, DM em grupo ou dependência nova é permitido.

### Key Entities

- **Conversa direta (`DmConversation`)**: linha de `dm_conversations` com `participant_a`, `participant_b` e os novos `participant_a_last_read_at`/`participant_b_last_read_at` (nulos).
- **Resumo de conversa (`DmConversationSummary`)**: projeção da listagem com par, prévia/última mensagem e `unread_count`.
- **Ator**: usuário autenticado; só ele tem a própria coluna de leitura alterada.
- **Par**: o outro participante; é o único `sender_id` cujas mensagens contam para o ator.
- **Instante de leitura**: `clock_timestamp()` no momento do `POST /read`, comparado com `dm_messages.created_at`.

## Success Criteria *(mandatory)*

- **SC-001**: 100% das listagens devolvem `unread_count` igual ao número de mensagens do par posteriores à última leitura do ator, e `0` quando não há mensagens do par, a conversa está vazia ou a leitura já cobriu tudo.
- **SC-002**: mensagens do próprio ator nunca incrementam a contagem; `NULL` conta todas as mensagens do par.
- **SC-003**: 100% dos `POST /read` válidos respondem `204`, zeram apenas a contagem do ator e são idempotentes; não-participante recebe `403` e cross-org/inexistente recebe `404`, sem mutação.
- **SC-004**: os 6 contratos novos passam, o piso `dms` fica em 17 e o gate relata 12 legs / 118 contratos; o e2e observa selo, marcação e persistência após reload.
- **SC-005**: zero realtime, zero dependência nova e zero regressão nos gates de frontend (`check`, `lint`, `test:unit`, `build`).

## Assumptions

- O volume de DMs 1:1 é pequeno o suficiente para calcular a contagem na listagem com o índice existente `dm_messages (conversation_id, created_at)`; não é necessário contador denormalizado.
- `unread_count` é calculado com `created_at` da mensagem (não `updated_at`); editar uma mensagem não a torna novamente não lida.
- As conversas novas nascem com `NULL` porque não há nada lido ainda; o backfill com `NOW()` vale apenas para linhas existentes no momento da migration.
- O frontend continua sem realtime; a lista reflete o estado do último `GET` e a marcação local após o `204`.
- O seed e2e tem Alice, Bob e Carol na org Acme e helper `runSql`, suficientes para o fixture por SQL.

## Non-Goals

- Realtime/WebSocket, badge no menu de navegação, push/e-mail ou som.
- Recibo de leitura visível ao par ("visto por"), presença ou "digitando…".
- Contagem por mensagem, mute/silenciar, arquivamento, ordenação por não lidas ou paginação por cursor.
- DMs em grupo, anexos, threads, mudanças de RBAC ou redesign da tela.
- Alterar o contrato de criação de conversa ou de mensagens além do campo aditivo `unread_count`.
