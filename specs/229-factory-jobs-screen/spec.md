# Feature Specification: Tela de jobs da fábrica no Flora Workspace

**Feature Branch**: `feature/229-factory-jobs-screen`

**Created**: 2026-12-20

**Status**: Draft

**Input**: User description: "Preciso de uma tela no Flora Workspace que exiba o que está sendo produzido na mdmv-dark-factory: jobs em andamento, parados para aprovação (com o checklist do ESTADO FINAL ACEITÁVEL), demandando atenção do SWE e prontos para entrega; com formatos de exibição alternáveis e prévia de mídia."

**Upstream**: `autonoma-plugin` assessment `flora-factory-jobs-monitor` (202, `Veredito: go` conditional) e hub endpoint `factory-jobs/1` (spec 707 no `mdmv-dark-factory`, PR #1585 pendente de merge). Consumidor deste ciclo: o operador SWE no Flora Workspace.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Quatro filas ancoradas (Priority: P1)

O operador autorizado abre a tela no Flora e vê as quatro filas com estado, idade,
dono e link por item.

**Why this priority**: é a capacidade pedida e o consumidor do endpoint do hub.

**Independent Test**: com a rota server-side mockada por fixtures `factory-jobs/1`,
abrir a página e conferir filas, ordem e âncoras.

**Acceptance Scenarios**:

1. **Given** resposta válida do hub, **When** a página carrega, **Then** as quatro filas aparecem com contagem e itens.
2. **Given** item sem link/timestamp, **Then** é rotulado desconhecido, nunca pronto.
3. **Given** hub indisponível, **Then** erro explícito com retry, nunca vazio enganoso.

---

### User Story 2 - Checklist de aprovação (Priority: P1)

Um item aguardando aprovação mostra os critérios do ESTADO FINAL ACEITÁVEL com resultado e âncora.

**Why this priority**: evita aprovação prematura.

**Independent Test**: fixtures de checklist completo, incompleto e com `N/A` de UI/UX.

**Acceptance Scenarios**:

1. **Given** UI alterada sem mídia, **Then** o critério falha e o item não é apto.
2. **Given** sem UI/UX, **Then** a linha exata `N/A — sem superfície de usuário` aparece.
3. **Given** CI não verde, **Then** não apto.

---

### User Story 3 - Troca de formato (Priority: P2)

O operador alterna entre tabela (padrão) e quadro, preservando filtros e estado na URL.

**Why this priority**: pedido explícito de formatos alternáveis.

**Independent Test**: alternar, recarregar e conferir persistência.

**Acceptance Scenarios**:

1. **Given** a tela, **Then** tabela é o padrão.
2. **Given** o quadro, **Then** colunas por estado com WIP visível.
3. **Given** a troca, **Then** filtros e item selecionado persistem na URL.

---

### User Story 4 - Prévia de mídia acessível (Priority: P2)

O operador vê a prévia ampliada de uma imagem por mouse, teclado e toque.

**Why this priority**: a proposta original perguntou sobre hover; a pesquisa recomenda popover/diálogo, não tooltip.

**Independent Test**: abrir por hover, foco e toque; fechar com Escape; sem armadilha de foco.

**Acceptance Scenarios**:

1. **Given** item com mídia, **When** hover ou foco, **Then** a prévia é popover/diálogo não modal, dismissível e persistente.
2. **Given** aberta, **Then** Escape fecha e o conteúdo é alcançável por teclado.
3. **Given** imagem quebrada, **Then** há alt text e legenda.

---

### User Story 5 - Acesso negado por padrão (Priority: P3)

Usuário sem autorização não vê dado da fábrica; a decisão é do servidor.

**Why this priority**: dados internos e token de serviço nunca vão ao cliente.

**Independent Test**: chamar a rota server-side sem sessão, com sessão sem permissão e com sessão autorizada.

**Acceptance Scenarios**:

1. **Given** sem sessão, **Then** 401 sem dado.
2. **Given** sessão sem permissão, **Then** 403 sem dado.
3. **Given** erro, **Then** nenhum token, nota ou `last_error` na resposta.

### Edge Cases

- Hub offline, resposta inválida, schema desconhecido: erro explícito, nunca fila vazia como sucesso.
- Sessão expirada ou permissão revogada no meio.
- Item stale, `unknown`, `halt=1`.
- Volume alto: paginação/filtro sem travar.
- Mídia grande ou ausente.
- Três vazios distintos: carregando, erro e filtro sem resultado.
- `N/A` de UI/UX ausente quando não há UI.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A tela MUST obter os dados por uma rota server-side do Flora (`+server.ts` com adapter-node); o browser MUST NOT chamar o hub diretamente nem receber o token de serviço.
- **FR-002**: A rota MUST validar a sessão Flora e exigir autorização server-side, negando por padrão. Acesso SWE-only no v1; ampliação exige decisão registrada (NC-3).
- **FR-003**: A rota MUST chamar o hub (`GET /factory/jobs`, contrato `factory-jobs/1`) com token de serviço vindo de ambiente do servidor, timeout e erro mapeado.
- **FR-004**: A UI MUST exibir as quatro filas com contagem, ordenação por risco → idade → bloqueio, e cada item com estado, fonte, timestamp, dono e link.
- **FR-005**: Estado desconhecido, incompleto ou stale MUST ser rotulado e MUST NOT aparecer como pronto/verde.
- **FR-006**: A fila de aprovação MUST exibir o checklist do ESTADO FINAL ACEITÁVEL com `pass|fail|unknown|na` e âncora por critério; item incompleto MUST NOT ser marcado apto.
- **FR-007**: A UI MUST oferecer tabela (padrão) e quadro com WIP, com estado da visão na URL.
- **FR-008**: A prévia de mídia MUST ser popover/diálogo acessível (Escape, foco, toque), nunca tooltip-only, com alt text e legenda.
- **FR-009**: Erros MUST ser explícitos e recuperáveis; a UI MUST distinguir carregando, erro e vazio de filtro.
- **FR-010**: A UI MUST atender WCAG 2.2 AA (status nunca só por cor, semântica de tabela, foco visível, alvos ≥24×24).
- **FR-011**: Nenhum dado sensível (`last_error`, nota crua, token, segredo, path de outra sessão) MUST chegar ao cliente ou ao log.
- **FR-012**: Os testes MUST ser determinísticos (vitest com mocks, sem rede real, relógio fixo); o fluxo MUST ter teste axe.
- **FR-013**: A implementação MUST respeitar a fronteira cross-repo: nenhum import entre Flora, fábrica e `autonoma-plugin`; o contrato continua no bridge.

### Key Entities

- **FactoryQueueResponse**: envelope `factory-jobs/1` (schema, generated_at, queues, items, errors).
- **QueueItem**: item de uma fila com estado, fonte, timestamp, dono, stale, links e checklist.
- **ChecklistCriterion**: critério com resultado e âncora.
- **ViewPreference**: formato, filtros, ordenação e item selecionado na URL.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: O operador completa a triagem em < 1 minuto sem CLI.
- **SC-002**: 100% dos itens exibidos têm fonte, timestamp e link; 0 desconhecidos verdes.
- **SC-003**: 0 itens aptos com checklist incompleto; `N/A` explícito quando não há UI.
- **SC-004**: 0 dados da fábrica visíveis sem autorização server-side.
- **SC-005**: 0 violações axe WCAG 2.2 AA no fluxo principal.
- **SC-006**: Testes determinísticos cobrindo derivação, erros e autorização.

## Assumptions

- O contrato `factory-jobs/1` do hub é a fonte de dados; enquanto o PR do hub não estiver em `dev`, o desenvolvimento usa fixtures do contrato e marca a integração real como `[NV]`.
- Acesso SWE-only no v1 (NC-3): a permissão concreta (`factory:read` nova ou admin existente) é spike do plan `[NV]`.
- A tela vive em `apps/frontend` sob `(app)/factory`, reusando `ApiClient`, `PermissionStore`, tokens de UI e i18n pt-BR.
- O hub autentica o Flora por token de serviço; o valor vem de ambiente do servidor, nunca do cliente.
- Volume real de jobs `[NV]`; a UI pagina/filtra desde o início.

## Fora de escopo

Ações de escrita (aprovar/mesclar/cancelar), DAG/timeline/matriz, multiusuário amplo, SSE/WebSocket, mudanças no hub além do contrato já especificado, mudanças no `autonoma-plugin`, deploy e merge em `main` (Tier 4 / SE-gated).
