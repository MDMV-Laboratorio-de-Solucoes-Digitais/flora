# Feature Specification: Mensagens diretas na navegação autenticada

**Feature Branch**: `148-dms-navigation`
**Created**: 2026-12-03
**Status**: Implemented (local validation passed; remote CI pending)
**Input**: Expor a rota `/dms` existente na sidebar do app autenticado.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Descobrir e abrir Mensagens diretas pela sidebar (Priority: P1)

Como membro autenticado de uma organização, quero ver "Mensagens diretas" na navegação do app e clicar nela para abrir `/dms`, sem precisar digitar a URL.

**Why this priority**: é o problema central — a funcionalidade existe, mas não é descobrível.

**Independent Test**: autenticar, selecionar organização, verificar o item na sidebar, clicar e confirmar URL `/dms` e heading "Mensagens diretas".

**Acceptance Scenarios**:

1. **Given** um membro autenticado com organização selecionada e a sidebar expandida, **When** ele observa a navegação, **Then** vê o item "Mensagens diretas" com `href="/dms"` após Arquivos e antes de Notificações.
2. **Given** o item visível, **When** ele clica em "Mensagens diretas", **Then** a URL vira `/dms` e o heading de nível 1 "Mensagens diretas" fica visível.
3. **Given** que ele está em `/dms`, **When** recarrega a página, **Then** os guards existentes continuam valendo (sem sessão → `/login`; sem organização → `/select-org`).

---

### User Story 2 - Usar a navegação com a sidebar colapsada (Priority: P2)

Como membro autenticado que colapsa a sidebar, quero que o item de DMs continue identificável por tecnologia assistiva e por tooltip/nome acessível.

**Why this priority**: o shell já suporta colapso; um item sem nome acessível violaria WCAG 2.2 AA e o padrão dos itens vizinhos.

**Independent Test**: colapsar a sidebar e verificar que o link de DMs mantém nome acessível "Mensagens diretas"; expandir e verificar o rótulo visível.

**Acceptance Scenarios**:

1. **Given** a sidebar colapsada, **When** o item de DMs é inspecionado, **Then** o link tem `aria-label="Mensagens diretas"` e permanece focável.
2. **Given** a sidebar colapsada, **When** o usuário expande a sidebar, **Then** o rótulo visível "Mensagens diretas" aparece e o `aria-label` redundante deixa de ser necessário.

### Edge Cases

- Sessão expirada ao clicar no item: o guard de `/dms`/layout redireciona para `/login`, sem renderizar conteúdo protegido.
- Organização ainda não selecionada: redireciona para `/select-org`, como qualquer rota do grupo `(app)`.
- Viewport estreito: a sidebar colapsa; o item mantém nome acessível e href.
- Rota `/dms` indisponível pela API: a navegação e o heading continuam funcionando; erros de dados são da tela existente, não desta fatia.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A sidebar do grupo `(app)` MUST exibir um item "Mensagens diretas" com `href="/dms"`, usando a chave i18n existente `nav.directMessages` e o ícone `MessageCircle` de `@lucide/svelte`; o item MUST ficar após "Arquivos" e antes de "Notificações".
- **FR-002**: Com a sidebar expandida, o item MUST mostrar o rótulo visível "Mensagens diretas"; com a sidebar colapsada, o link MUST expor `aria-label` com o mesmo texto e permanecer focável, sem nome acessível duplicado no estado expandido.
- **FR-003**: A mudança MUST preservar os guards de autenticação/organização existentes do layout e da página, os quatro itens atuais (Canais, Tarefas, Arquivos, Notificações), seus hrefs, ordem relativa e comportamento de badge de notificações.
- **FR-004**: O smoke e2e MUST verificar o item (nome acessível e `href`), o clique com URL `/dms` e heading de nível 1, e MUST executar axe WCAG 2.2 AA em `/dms` sem achados novos; nenhuma alteração de backend, API, migration ou contrato é permitida.

### Key Entities

- **Item de navegação**: link da sidebar com rótulo, ícone, href e nome acessível condicional ao colapso.
- **Membro autenticado**: consumidor do shell; já possui sessão e organização selecionada.

## Success Criteria *(mandatory)*

- **SC-001**: 100% dos membros autenticados encontram "Mensagens diretas" na sidebar expandida e chegam a `/dms` em um clique.
- **SC-002**: O item colapsado é anunciado como "Mensagens diretas" por leitor de tela, sem rótulo duplicado no estado expandido.
- **SC-003**: O smoke e2e cobre link, href, navegação, heading e axe de `/dms`; zero achados novos de WCAG 2.2 AA.
- **SC-004**: Zero regressão nos quatro itens existentes, nos guards e no comportamento de notificações (mesmos hrefs e ordem relativa).

## Assumptions

- `nav.directMessages` e `dms.title` permanecem em pt-BR; não há requisito de novo idioma nesta fatia.
- A sidebar inicia expandida (`isSidebarOpen = $state(true)`), como hoje.
- A tela `/dms` e sua API continuam como entregues no ciclo 146; esta fatia não as altera.

## Non-Goals

- Realtime/WebSocket, contagem ou estado de não lidos, edição/exclusão de DMs, anexos, busca em DMs.
- Command palette, menu mobile dedicado, redesign do shell, mudanças de backend/API/migration.
