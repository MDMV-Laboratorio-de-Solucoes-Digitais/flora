# Feature Specification: Editar e excluir DMs do próprio autor

**Feature Branch**: `150-dm-edit-delete`
**Created**: 2026-12-03
**Status**: Implemented (local validation passed; remote CI pending)
**Input**: Permitir que o autor edite ou exclua suas próprias mensagens diretas, com escopo de participante/autor, UI com selo "editada" e sem migration.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Editar uma mensagem direta própria (Priority: P1)

Como autor de uma DM, quero corrigir o texto de uma mensagem que já enviei, para não deixar um erro ou uma informação desatualizada no histórico da conversa.

**Why this priority**: é a lacuna central — hoje o conteúdo de uma DM é imutável, mesmo quando o autor percebe o erro imediatamente.

**Independent Test**: com Alice autenticada, enviar uma mensagem para Bob, acionar "Editar", alterar o texto e salvar; recarregar a conversa e verificar o novo conteúdo e o selo "editada".

**Acceptance Scenarios**:

1. **Given** uma DM de Alice para Bob, **When** Alice faz `PATCH` no próprio endpoint com conteúdo válido, **Then** a resposta é `200` com o conteúdo aparado e `updated_at` posterior, e a mensagem listada para Alice e Bob mostra o novo texto.
2. **Given** a mensagem editada, **When** Alice ou Bob recarrega a conversa, **Then** o texto novo persiste e a UI de Alice exibe o selo "editada".
3. **Given** um conteúdo com espaços nas extremidades, **When** Alice salva a edição, **Then** o valor persistido e retornado é o texto aparado.

---

### User Story 2 - Excluir uma mensagem direta própria (Priority: P1)

Como autor de uma DM, quero excluir uma mensagem que enviei por engano, para retirar do histórico do par um conteúdo que não deveria permanecer.

**Why this priority**: é a outra metade da gestão básica de mensagem e o único caminho de remoção sem intervenção manual no banco.

**Independent Test**: com Alice autenticada, enviar uma mensagem para Bob, acionar "Excluir", confirmar e verificar que o texto desaparece da conversa e de uma nova consulta.

**Acceptance Scenarios**:

1. **Given** uma DM de Alice para Bob, **When** Alice faz `DELETE` no próprio endpoint, **Then** a resposta é `204`, a linha é removida e a mensagem deixa de aparecer para os dois participantes.
2. **Given** uma conversa com apenas uma mensagem, **When** Alice a exclui, **Then** a conversa permanece acessível e a thread exibe o estado vazio.
3. **Given** uma tentativa de excluir novamente a mesma mensagem, **When** o `DELETE` é repetido, **Then** a resposta é `404` e nenhum outro dado é afetado.

---

### User Story 3 - Impedir mutação por quem não é o autor (Priority: P1)

Como participante de uma DM (ou membro da organização fora da conversa), não devo conseguir editar ou excluir uma mensagem de outra pessoa, nem atingir uma mensagem por meio de uma conversa à qual ela não pertence.

**Why this priority**: sem essa guarda, os novos endpoints virariam um caminho de alteração/remoção de conteúdo alheio.

**Independent Test**: com Alice/Bob em uma conversa e Carol fora dela, tentar `PATCH`/`DELETE` como Bob (não-autor), como Carol (não-participante) e com uma mensagem de outra conversa; verificar `403`, `403` e `404`, respectivamente, sem alteração de conteúdo.

**Acceptance Scenarios**:

1. **Given** uma mensagem de Alice na conversa Alice/Bob, **When** Bob tenta `PATCH` ou `DELETE`, **Then** recebe `403` e a mensagem permanece inalterada.
2. **Given** a mesma mensagem, **When** Carol, que não participa da conversa, tenta `PATCH` ou `DELETE`, **Then** recebe `403` sem revelar se a mensagem existe.
3. **Given** duas conversas de Alice (com Bob e com Carol), **When** Alice usa o path da conversa com Carol para editar/excluir uma mensagem da conversa com Bob, **Then** recebe `404` e nada é alterado.
4. **Given** um `message_id` inexistente, **When** um participante tenta `PATCH` ou `DELETE`, **Then** recebe `404`.

---

### Edge Cases

- **Conteúdo vazio ou só espaços**: após `trim`, a edição MUST ser rejeitada com `422` e o conteúdo original MUST permanecer.
- **Limite de tamanho**: exatamente 10000 caracteres MUST ser aceito; 10001 MUST ser rejeitado com `422`, coerente com o `CHECK` do schema e com o envio.
- **Unicode**: o limite é contado em caracteres (`chars().count()` / `char_length`), não em bytes.
- **Mensagem de outra conversa**: mesmo que o chamador seja participante do path e autor da mensagem, a operação MUST ser `404` porque a mensagem não pertence àquela conversa.
- **Não-participante**: a checagem de participação MUST ocorrer antes da busca da mensagem, para não criar oráculo de existência; o resultado é `403`.
- **Exclusão da última mensagem**: a conversa e a lista de conversas continuam existindo; a prévia da última mensagem deve ser recalculada/limpa na UI.
- **Edição sem mudança**: um `PATCH` com o mesmo conteúdo ainda atualiza `updated_at` e responde `200`; a UI pode evitar a chamada quando o texto não mudou.
- **Edição concorrente/exclusão**: se a mensagem for excluída antes do `PATCH`, a resposta é `404`; não há restauração.
- **Troca de conversa com editor aberto**: o estado de edição/confirmação de exclusão MUST ser limpo ao trocar de conversa, para não aplicar uma ação ao `message_id` de outra thread.
- **Isolamento por organização**: toda busca/atualização/exclusão MUST incluir `organization_id` da sessão; um UUID de outra org não é acessível.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001 — Editar a própria DM**: o sistema MUST expor `PATCH /api/v1/dms/{conversation_id}/messages/{message_id}` com corpo `{ "content": string }`. Quando o chamador é o autor da mensagem, a operação MUST persistir o conteúdo aparado, atualizar `updated_at` e responder `200` com a representação atualizada (incluindo autor enriquecido). A mensagem editada MUST refletir o novo conteúdo para ambos os participantes.
- **FR-002 — Excluir a própria DM**: o sistema MUST expor `DELETE /api/v1/dms/{conversation_id}/messages/{message_id}`. Quando o chamador é o autor, a operação MUST remover a linha de `dm_messages` e responder `204` sem corpo; a mensagem MUST deixar de aparecer em listagens e novas consultas.
- **FR-003 — Escopo de autor e participante**: em ambas as rotas, o sistema MUST verificar primeiro que o chamador participa da conversa do path (`403` caso contrário), depois que a mensagem pertence a essa conversa e organização (`404` caso contrário) e, por fim, que o chamador é o autor (`403` caso contrário). Nenhuma dessas rejeições pode alterar conteúdo ou remover a mensagem, e a ordem não pode revelar a existência de mensagens de terceiros.
- **FR-004 — Validação de conteúdo na edição**: o conteúdo MUST ser aparado com `trim`; depois do `trim`, MUST ter entre 1 e 10000 caracteres. Conteúdo vazio/só espaços ou acima de 10000 caracteres MUST ser rejeitado com `422` e a mensagem original MUST permanecer intacta. O limite MUST ser contado em caracteres, consistente com o envio e com o `CHECK` do schema.
- **FR-005 — Ações na UI e selo de edição**: na página `/dms`, cada mensagem do usuário autenticado MUST oferecer "Editar" e "Excluir"; mensagens de outros autores MUST NOT exibir essas ações. A edição MUST ser inline (com Salvar/Cancelar), a exclusão MUST pedir confirmação, os erros MUST ser anunciados acessivelmente e uma mensagem cujo `updated_at` difira de `created_at` MUST exibir o selo "editada". O estado de edição/confirmação MUST ser limpo ao trocar de conversa.
- **FR-006 — Contratos DB e e2e**: a entrega MUST adicionar 5 contratos de banco ignorados cobrindo edição, exclusão, não-autor, não-participante e mensagem fora da conversa; atualizar o piso `dms` de 6 para 11 e o total de 107 para 112 em `.github/workflows/rust.yml` e `scripts/ci/check_gate_integrity.py`; e MUST estender o smoke e2e para enviar, editar (verificando o selo) e excluir uma DM. Nenhuma migration, alteração de schema, realtime ou dependência nova é permitida.

### Key Entities

- **Mensagem direta (`DmMessage`)**: linha de `dm_messages` com `id`, `conversation_id`, `organization_id`, `sender_id`, `content`, `created_at` e `updated_at`.
- **Autor**: usuário autenticado cujo `user_id` é igual a `DmMessage.sender_id`; único habilitado a editar/excluir.
- **Participante**: usuário presente em `dm_conversations.participant_a`/`participant_b`; condição necessária para acessar a conversa.
- **Selo "editada"**: indicador de UI derivado de `updated_at != created_at`, sem novo campo de API ou schema.

## Success Criteria *(mandatory)*

- **SC-001**: 100% das edições válidas do autor persistem o conteúdo aparado e um `updated_at` posterior; o novo texto aparece para ambos os participantes após recarregar.
- **SC-002**: 100% das exclusões do autor removem a mensagem da conversa e de novas consultas, mantendo a conversa acessível e exibindo o estado vazio quando aplicável.
- **SC-003**: 100% das tentativas de não-autor e não-participante retornam `403`, e 100% das mensagens fora da conversa retornam `404`, sem qualquer mutação.
- **SC-004**: os 5 contratos novos passam, o piso `dms` fica em 11 e o gate relata 12 legs / 112 contratos; o e2e de enviar → editar → selo → excluir passa em banco isolado.
- **SC-005**: zero migration/schema, zero realtime e zero regressão nos gates de frontend (`check`, `lint`, `test:unit`, `build`).

## Assumptions

- O schema atual de `dm_messages` é suficiente: `content` e `updated_at` já existem e a constraint de 1..10000 já está aplicada.
- A exclusão desejada é física (o DoD fala em "removes"); não há requisito de auditoria, tombstone ou restauração nesta fatia.
- Os handlers de DM continuam usando métodos inerentes de `PgDmRepository`, como já fazem para leitura/criação; o trait `DmRepository` não precisa mudar.
- As chaves i18n de edição/exclusão do chat (`chat.edit`, `chat.delete`, `chat.save`, `chat.cancel`, `chat.deleteConfirm`, `chat.edited`, `chat.editPlaceholder`, `error.editMessage`, `error.deleteMessage`) são reutilizáveis em `/dms`.
- O seed e2e contém Alice Admin (autora), Bob Builder e Carol Viewer na org Acme, suficientes para as guardas de não-autor e não-participante.

## Non-Goals

- Realtime/WebSocket para propagar edição/exclusão, contagem de não lidos, anexos ou DMs em grupo.
- Soft delete, tombstone, histórico de versões, restauração, janela de edição ou limite de edições.
- Moderação administrativa, denúncia, bloqueio de usuário ou exclusão "para mim" versus "para todos".
- Alterar o schema, criar migration, mudar o contrato de listagem/criação de conversas ou o RBAC.
- Redesenhar a página de DMs, o composer ou a navegação.
