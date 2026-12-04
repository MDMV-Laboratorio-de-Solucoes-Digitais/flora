# Intake - 148: Mensagens diretas na navegação autenticada

- **Slug**: `148-dms-navigation` · **Criado**: 2026-12-03 · **Classificação**: `IMPLEMENTACAO`
- **Ideia (como capturada)**: "expor a rota `/dms` existente na sidebar do app autenticado".
- **Reformulada**: adicionar o item "Mensagens diretas" (`href="/dms"`) à sidebar de `(app)`, com rótulo visível quando expandida e `aria-label` quando colapsada, sem alterar guards, rotas ou backend; cobrir por smoke e axe.
- **Origem**: `/dms` foi entregue no ciclo 146 (`.specify/assessments/146-dms/`), mas `apps/frontend/src/routes/(app)/+layout.svelte:154-196` lista apenas Canais, Tarefas, Arquivos e Notificações. A chave de i18n `nav.directMessages` já existe (`apps/frontend/src/lib/i18n/pt-BR.ts:79`), assim como a rota e a tela (`apps/frontend/src/routes/(app)/dms/+page.svelte`).
- **Contexto/consumidor**: membro autenticado de uma organização; hoje só alcança DMs digitando a URL. O layout já exige sessão e organização (`enforceAuth`, linhas 45-56) e a página repete os guards no `onMount` (linhas 189-196).
- **Aberto**: nenhum bloqueio. Ícone `MessageCircle` (`@lucide/svelte`) e posição após Arquivos são derivados do padrão existente dos demais itens.
