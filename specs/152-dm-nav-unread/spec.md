# Feature Specification: Total de não lidos na navegação

**Feature Branch**: `152-dm-nav-unread`
**Created**: 2026-12-04
**Status**: Implemented (local PASS; CI remoto `[NV]` e ACR pendentes)
**Input**: Expor o total de mensagens de DM não lidas pelo ator em `GET /api/v1/dms/unread-count` e mostrar esse total em um selo acessível no item "Mensagens diretas" da navegação, sem migration e reutilizando o estado de leitura do ciclo 151.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ver o total de DMs não lidas na sidebar (Priority: P1)

Como membro autenticado, quero ver na navegação lateral quantas mensagens de DM do par ainda não li, para perceber mensagens novas mesmo estando em canais, tarefas ou arquivos, sem abrir `/dms`.

**Why this priority**: é o valor central — hoje o sinal de não lidas só existe dentro da tela de DMs.

**Independent Test**: com Alice autenticada e uma mensagem do Bob inserida por SQL, carregar `/tasks` e verificar que o item de DMs da sidebar mostra um selo com `1` e rótulo `dms.unreadCountTotal`; o mesmo selo aparece com a sidebar aberta e recolhida.

**Acceptance Scenarios**:

1. **Given** Alice participa de uma conversa com Bob e ainda não leu a última mensagem dele, **When** a aplicação carrega em `/tasks`, **Then** o item "Mensagens diretas" da sidebar mostra o total `1`.
2. **Given** Alice tem duas conversas com mensagens do par não lidas (2 de Bob e 3 de Carol), **When** o layout busca o total, **Then** o selo mostra `5`.
3. **Given** Alice não tem conversas ou todas as mensagens do par já foram lidas, **When** o layout busca o total, **Then** nenhum selo é renderizado.
4. **Given** a sidebar está recolhida, **When** há total maior que zero, **Then** o item de DMs continua exibindo o selo e seu `aria-label` inclui o total.

---

### User Story 2 - Zerar o total ao ler uma conversa (Priority: P1)

Como membro, quero que o total na sidebar diminua/desapareça quando eu abro uma conversa e marco suas mensagens como lidas, para que o selo reflita o que já vi.

**Why this priority**: sem sincronização, o selo ficaria preso em um valor antigo e perderia confiança.

**Independent Test**: com o selo total em `1`, clicar na conversa do Bob em `/dms`; o `POST /read` responde `204` e o selo total some imediatamente; após reload, o total persiste em zero.

**Acceptance Scenarios**:

1. **Given** o total é `1` e Alice abre a conversa com Bob, **When** `markConversationRead` conclui com `204`, **Then** o selo total desaparece sem novo carregamento da página.
2. **Given** a leitura foi persistida, **When** Alice recarrega a aplicação, **Then** o layout busca o total e não renderiza o selo.
3. **Given** a chamada de marcação falha, **When** Alice abre a conversa, **Then** as mensagens continuam visíveis e o total anterior é preservado (falha não fatal).
4. **Given** Alice envia uma mensagem própria, **When** o total é recalculado, **Then** a mensagem dela não incrementa o selo.

---

### User Story 3 - Total escopado ao ator e à organização (Priority: P2)

Como membro de uma organização, quero que o total considere apenas as minhas conversas na organização atual, para que DMs de outra organização ou de outro membro não apareçam no meu selo.

**Why this priority**: sem tenancy e escopo de ator, o número vazaria atividade de outro tenant ou de colegas.

**Independent Test**: com Alice e Bob na mesma organização e Carol em outra, o total de Alice conta apenas as mensagens do par nas conversas dela; o de Bob é independente; a resposta exige sessão com organização.

**Acceptance Scenarios**:

1. **Given** Alice e Bob participam da mesma conversa, **When** Bob envia duas mensagens e Alice consulta o total, **Then** o total de Alice é `2`.
2. **Given** Alice enviou mensagens próprias, **When** ela consulta o total, **Then** as próprias mensagens não entram na soma.
3. **Given** uma conversa em outra organização, **When** Alice consulta o total, **Then** ela não contribui para o número.
4. **Given** uma requisição sem sessão ou sem organização selecionada, **When** chama `GET /api/v1/dms/unread-count`, **Then** recebe o erro de autenticação/organização já padronizado, sem corpo de contagem.

---

### Edge Cases

- **`last_read_at` nulo**: MUST contar todas as mensagens do par naquela conversa.
- **Conversa sem mensagens do par**: MUST contribuir com `0`.
- **Ator sem conversas**: MUST responder `0`, não erro.
- **Mensagens do próprio ator**: MUST NOT entrar na soma em nenhuma circunstância.
- **Mensagem do par após leitura**: MUST voltar a incrementar o total (o total usa `created_at > last_read_at`).
- **Organização/sessão**: `organization_id` vem de `require_org`; a query é sempre filtrada por organização e pelo ator.
- **Falha da API no layout**: MUST ser não fatal; a navegação continua e o selo mantém o último valor conhecido.
- **Falha de `markDmRead`**: MUST ser não fatal; a página mantém a contagem e as mensagens.
- **Corrida fetch × sincronização**: uma resposta atrasada do layout MUST NOT sobrescrever o total mais novo vindo de `/dms`.
- **Sidebar recolhida**: o selo MUST continuar visível e o botão MUST expor o total no nome acessível.
- **Sem realtime**: o total não é empurrado; ele é atualizado ao carregar a aplicação, ao entrar em `/dms` e ao marcar leitura.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001 — Endpoint de total**: a entrega MUST criar `GET /api/v1/dms/unread-count`, exigindo sessão e organização, respondendo `200` com `{ "unread_count": <i64> }`. O valor MUST ser a soma, em todas as conversas do ator na organização, das mensagens cujo `sender_id` é o par e cujo `created_at` é posterior ao `last_read_at` do ator; `last_read_at` nulo MUST contar todas as mensagens do par. Mensagens do próprio ator MUST NOT entrar na soma. Ator sem conversas ou sem mensagens do par MUST receber `0`.
- **FR-002 — Agregação no repositório**: a entrega MUST adicionar `total_unread_for_user_in_tx(executor, org_id, user_id) -> Result<i64>` em `flora-core/src/repositories/dm_repository.rs`, usando uma única query agregada sobre `dm_conversations`/`dm_messages`, com o mesmo predicado de par/`last_read_at` da listagem e cast explícito do `SUM` para `bigint`. A entrega MUST NOT criar migration, coluna, tabela ou índice; o schema do ciclo 151 é reutilizado.
- **FR-003 — Rota estática**: a rota `/unread-count` MUST ser registrada em `create_dms_router` antes das rotas `/{conversation_id}/...`, com DTO `DmUnreadCountResponse` contendo apenas `unread_count: i64`, e MUST usar `begin_tenant`/`finish_tenant_tx` como as demais rotas de leitura.
- **FR-004 — Store compartilhada**: a entrega MUST criar `apps/frontend/src/lib/state/DmUnreadStore.svelte.ts` com `count` (`$state`), `refresh()` (busca `GET /api/v1/dms/unread-count` e aplica o valor) e `setFromConversations(conversations)` (soma `unreadCount` das conversas carregadas). `refresh` MUST ignorar respostas antigas após `setFromConversations`/`clear` e MUST tratar falha como não fatal. A instância exportada (`dmUnreadStore`) MUST ser única e compartilhada entre layout e página.
- **FR-005 — Selo acessível na navegação**: o layout `(app)` MUST buscar o total ao montar e ao trocar a chave de sessão/organização, limpando o valor quando a sessão/organização deixa de ser válida, e MUST renderizar um selo no item "Mensagens diretas" quando `count > 0`, tanto com a sidebar aberta quanto recolhida. O selo MUST exibir o número e um rótulo acessível derivado de `dms.unreadCountTotal`; no modo recolhido, o nome acessível do botão MUST incluir o total. Falha da busca MUST ser registrada como `warn` e não pode bloquear a navegação.
- **FR-006 — Sincronização em `/dms`**: a página `/dms` MUST chamar `dmUnreadStore.setFromConversations` após carregar a lista em `refresh` e após `markConversationRead` (que zera o `unreadCount` local somente após o `204`), de modo que o selo da sidebar reflita a leitura sem nova chamada de rede. `openConversation` MUST manter o total coerente após inserir uma conversa nova (`unreadCount: 0`). `sendMessage` MUST NOT alterar o total (mensagem própria não conta).
- **FR-007 — i18n**: a entrega MUST adicionar a chave `dms.unreadCountTotal` = `'Não lidas no total: {count}'` em `apps/frontend/src/lib/i18n/pt-BR.ts`, sem remover ou alterar `dms.unreadCount` (por conversa, do ciclo 151).
- **FR-008 — Contratos, pisos e e2e**: a entrega MUST adicionar 2 contratos de banco ignorados, `db_dm_total_unread_counts_peer_messages_only` e `db_dm_total_unread_after_read_is_zero`, cobrindo soma entre conversas/mensagens do par, exclusão das próprias, `0` sem pendências e total `0` após `POST /read`. MUST atualizar o piso `dms` de 17 para 19 e o total de 118 para 120 em `.github/workflows/rust.yml`, `scripts/ci/check_gate_integrity.py`, `AGENTS.md` e `README.md`. O e2e MUST observar o selo total `1` na sidebar (inclusive fora de `/dms`, após reload), a ausência após o clique/`markConversationRead` e a persistência após reload. Nenhum realtime, anexo, DM em grupo, polling ou dependência nova é permitido.

### Key Entities

- **Conversa direta (`dm_conversations`)**: linha com `participant_a`, `participant_b` e as colunas `participant_*_last_read_at` entregues em 151; é a fonte do escopo do ator e do instante de leitura.
- **Mensagem direta (`dm_messages`)**: mensagem com `conversation_id`, `organization_id`, `sender_id` e `created_at`; somente mensagens do par posteriores à leitura contam.
- **Total de não lidas**: número inteiro `>= 0` calculado no repositório e exposto em `{ unread_count }`.
- **Ator**: usuário autenticado; o total é sempre calculado para ele e para a organização da sessão.
- **Par**: o outro participante da conversa; é o único `sender_id` cujas mensagens contam.

## Success Criteria *(mandatory)*

- **SC-001**: 100% das chamadas autenticadas a `GET /api/v1/dms/unread-count` retornam a soma exata das mensagens do par após a última leitura do ator em todas as conversas, e `0` quando não há pendências.
- **SC-002**: mensagens do próprio ator nunca incrementam o total; `last_read_at` nulo conta todas as mensagens do par; o total de um ator não é afetado pelo de outro nem por outra organização.
- **SC-003**: o selo da sidebar aparece com o total correto fora de `/dms`, inclusive com a sidebar recolhida, e desaparece imediatamente após a leitura de uma conversa; reload mantém o estado persistido.
- **SC-004**: os 2 contratos novos passam, o piso `dms` fica em 19 e o gate relata 12 legs / 120 contratos; o e2e observa selo total `1`, ausência após leitura e persistência.
- **SC-005**: zero migration, zero realtime, zero dependência nova e zero regressão nos gates de frontend (`check`, `lint`, `test:unit`, `build`).

## Assumptions

- O volume de DMs 1:1 é pequeno o suficiente para uma query agregada sob demanda com o índice existente `idx_dm_messages_conversation_created`; não é necessário contador denormalizado.
- O total usa `created_at` da mensagem, não `updated_at`; editar uma mensagem não a torna novamente não lida.
- O layout já é montado uma vez por sessão de aplicação; a busca no mount/contexto é suficiente para a primeira exibição, e `/dms` mantém o valor atualizado durante a navegação.
- Falha de rede na busca do total ou na marcação de leitura não é tratada como erro de página; o comportamento é degradado, nunca bloqueante.
- O e2e tem Alice e Bob na org Acme, helper `runSql` e o passo `7d` existente, suficientes para semear a mensagem e validar o selo total no mesmo fluxo.

## Non-Goals

- Realtime/WebSocket, polling, push/e-mail ou som.
- Badge por conversa (já entregue em 151), recibo de leitura visível ao par, presença ou "digitando…".
- Contagem por mensagem, mute/silenciar, arquivamento, ordenação por não lidas ou paginação.
- DMs em grupo, anexos, threads, mudanças de RBAC ou redesign da sidebar/tela.
- Alterar o contrato de `GET /api/v1/dms`, o contrato de mensagens ou o schema de banco.
