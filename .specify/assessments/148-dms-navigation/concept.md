# Concept - 148: Mensagens diretas na navegação autenticada

- **Slug**: `148-dms-navigation` · **Criado**: 2026-12-03

## Opções

1. **Item na sidebar (recomendada)**
   - `Button` com `href="/dms"`, ícone `MessageCircle`, rótulo `t['nav.directMessages']` quando expandida e o mesmo texto em `aria-label` quando colapsada, inserido após Arquivos e antes de Notificações.
   - Custo: ~10 linhas em um arquivo + assertions no smoke. Reusa i18n, guards e padrão de acessibilidade existentes.

2. **Command palette global**
   - Atalho + busca para rotas, incluindo `/dms`.
   - Custo: componente, estado de teclado, lista de comandos, testes e decisão de UX; não entrega descoberta visual no shell e amplia o escopo muito além do problema.

3. **Não fazer**
   - Mantém a rota acessível apenas por URL; custo zero imediato, mas a entrega do ciclo 146 continua sem descoberta e o shell permanece inconsistente.

## Recomendação

Opção 1. É a menor mudança que fecha o problema inteiro, usa exclusivamente padrões já instalados (`Button` com `href`, `@lucide/svelte`, chave i18n existente) e pode ser verificada pelo mesmo smoke/axe que já cobre as rotas vizinhas.

## Escopo e apetite

- **Apetite**: small — um arquivo de UI, um arquivo de teste, sem backend/migration/dependência.
- **In**: item de sidebar (expandido e colapsado), ícone, href `/dms`, assertions e2e de link/URL/heading e axe em `/dms`.
- **Trade-offs**: o item aumenta a densidade da sidebar; aceito porque DMs é um módulo P0 e os demais módulos já ocupam o mesmo espaço. Não há indicação de não lidos nesta fatia.
- **Fora de escopo**: realtime/WebSocket, contagem/estado de não lidos, edição/exclusão de mensagens, anexos, busca em DMs, command palette, mudanças de backend/API, redesign do shell ou menu mobile dedicado.
