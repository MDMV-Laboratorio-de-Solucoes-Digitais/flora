# Feature Specification: Limpar rascunho ao trocar de conversa em DMs

**Feature Branch**: `149-dm-draft-reset`
**Created**: 2026-12-03
**Status**: Implemented (local validation passed; remote CI pending)
**Input**: Corrigir o composer de `/dms` para não carregar o rascunho da conversa anterior ao trocar de par.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Trocar de conversa sem carregar o texto da anterior (Priority: P1)

Como membro autenticado que conversa com vários pares, quero que o campo de mensagem fique vazio ao selecionar outra conversa, para não enviar por engano um texto escrito para outra pessoa.

**Why this priority**: é o defeito central — risco de misdirecionamento e vazamento de conteúdo entre pares.

**Independent Test**: abrir duas conversas distintas, digitar um texto na primeira, trocar para a segunda e verificar que o composer está vazio e o botão de envio desabilitado.

**Acceptance Scenarios**:

1. **Given** duas conversas existentes e um rascunho digitado na conversa A, **When** o usuário clica na conversa B, **Then** o composer fica vazio, a thread de B é exibida e o botão de envio fica desabilitado até nova digitação.
2. **Given** uma conversa A aberta com rascunho, **When** o usuário abre uma conversa diferente pelo seletor de membro, **Then** o composer fica vazio ao exibir a nova conversa.
3. **Given** um rascunho na conversa A e um refresh que auto-seleciona outra conversa, **When** a lista é recarregada, **Then** o composer fica vazio na conversa auto-selecionada.

---

### User Story 2 - Preservar o rascunho quando não há troca efetiva (Priority: P2)

Como membro autenticado, quero que meu texto continue no campo quando a conversa não muda ou quando o envio falha, para não perder o que escrevi sem motivo.

**Why this priority**: a correção não pode introduzir perda de dados em no-ops nem transformar falha de envio em descarte de texto.

**Independent Test**: digitar um rascunho, clicar novamente na conversa já selecionada, reabrir a mesma conversa e provocar uma falha de envio; em todos os casos o texto permanece.

**Acceptance Scenarios**:

1. **Given** a conversa A selecionada com rascunho, **When** o usuário clica novamente em A, **Then** o rascunho permanece inalterado.
2. **Given** a conversa A selecionada com rascunho, **When** `openConversation` resolve para a própria A, **Then** o rascunho permanece inalterado.
3. **Given** um rascunho e uma falha de envio, **When** o erro é exibido, **Then** o rascunho permanece no composer para nova tentativa.

### Edge Cases

- **Envio em andamento durante a troca**: se a conversa mudar enquanto `sendDmMessage` está em voo, a mensagem não é anexada à thread nova e o rascunho da conversa nova não é apagado pela resposta antiga.
- **Refresh com a mesma conversa ainda presente**: a seleção é mantida e o rascunho não é limpo.
- **Refresh sem conversas**: `selectedConversationId` vira vazio; sem conversa não há composer habilitado e nenhum rascunho deve ser enviado.
- **Abertura de conversa já existente diferente da selecionada**: conta como troca e limpa o rascunho.
- **Rascunho só com espaços**: o envio já é bloqueado por `draft.trim()`; a limpeza na troca vale para qualquer conteúdo, inclusive espaços.
- **Falha ao carregar mensagens após a troca**: a seleção já mudou; o rascunho permanece limpo, pois pertence à conversa anterior.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `selectConversation` MUST limpar `draft` sempre que a conversa selecionada mudar; se `id === selectedConversationId`, MUST retornar sem limpar.
- **FR-002**: `openConversation` MUST limpar `draft` quando `openDm` abrir uma conversa diferente da selecionada; se a conversa resolvida for a mesma já selecionada, MUST preservar o rascunho.
- **FR-003**: `refresh` MUST limpar `draft` quando a auto-seleção mudar `selectedConversationId`; se a conversa selecionada continuar válida (mesmo id), MUST preservar o rascunho.
- **FR-004**: A limpeza MUST NOT ocorrer na mesma conversa nem em falha de envio: `sendMessage` continua limpando `draft` apenas após sucesso, e o `catch` de envio não pode descartar o texto.
- **FR-005**: O smoke e2e MUST reproduzir o defeito — digitar em uma conversa A, trocar para uma conversa B e verificar composer vazio — e MUST cobrir ao menos os caminhos de clique e de abertura; nenhuma alteração de backend, API, migration ou contrato é permitida.

### Key Entities

- **Rascunho (`draft`)**: texto local do composer, único por tela e não persistido.
- **Conversa selecionada (`selectedConversationId`)**: identifica a thread exibida; sua mudança é o gatilho canônico de limpeza.
- **Membro autenticado**: consumidor do composer; par das conversas 1:1.

## Success Criteria *(mandatory)*

- **SC-001**: 100% das trocas de conversa (clique, abertura e auto-seleção) exibem composer vazio, sem possibilidade de enviar o texto da conversa anterior.
- **SC-002**: Nenhum rascunho é perdido em clique repetido, reabertura da mesma conversa ou falha de envio.
- **SC-003**: O smoke e2e reproduz "digitar em A → trocar para B → campo vazio" de forma determinística no banco isolado.
- **SC-004**: Zero mudança em backend, API, schema, migrations, i18n ou arquivos Rust; zero regressão no envio bem-sucedido (que continua limpando o campo).

## Assumptions

- O composer é único por tela e o produto não oferece rascunhos por conversa nesta fatia.
- A lista de conversas vem de `listDms` e a abertura é idempotente via `openDm`.
- O seed de e2e contém Alice (autora), Bob e Carol na mesma organização, suficientes para duas conversas distintas.

## Non-Goals

- Rascunhos por conversa, persistência em `localStorage`/banco ou restauração entre sessões.
- Aviso, confirmação ou undo ao descartar rascunho.
- Alterar endpoints, repositórios, schema ou qualquer arquivo Rust.
- Redesign do composer, realtime, anexos ou contagem de não lidos.
