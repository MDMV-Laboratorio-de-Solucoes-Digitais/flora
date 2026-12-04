# Plan - 148: Mensagens diretas na navegação autenticada

## Arquivos

1. `apps/frontend/src/routes/(app)/+layout.svelte`
   - importar `MessageCircle` de `@lucide/svelte` (bloco de imports, linhas 12-22);
   - inserir um `Button` com `href="/dms"` **após** o item Arquivos (linha 181) e **antes** do item Notificações (linha 182), reusando o padrão dos vizinhos:
     `class="w-full justify-start {isSidebarOpen ? 'px-3' : 'justify-center px-0'}"`,
     `aria-label={isSidebarOpen ? undefined : t['nav.directMessages']}`,
     `<MessageCircle class="h-4 w-4 {isSidebarOpen ? 'mr-2' : ''}" />` e `<span>` condicional com `t['nav.directMessages']`.
2. `apps/frontend/tests/e2e/seed-flow.e2e.ts`
   - inserir o passo de DMs entre a auditoria de `/tasks` (linha 88) e o bloco de `/channels` (linha 90):
     localizar o link por `getByRole('link', { name: t['nav.directMessages'] })`, validar `href="/dms"`, clicar, esperar `/\/dms$/` e o heading `t['dms.title']` nível 1, executar `auditAccessibility(page, '/dms')`;
   - opcional determinístico: colapsar via botão `t['nav.closeSidebar']`, validar o link ainda com nome acessível e reabrir via `t['nav.openSidebar']`.

## Ordem de execução

T001 (link + ícone) → T002 (assertions + axe) → T003 (evidência) → T004 (validate/release) → T005 (ACR).

## Comandos

- `cd apps/frontend && bun run check`
- `bun run lint`
- `bun run test:unit -- --run --project server`
- `bun run build`
- `CI=1 PGPORT=5432 npx playwright test tests/e2e/seed-flow.e2e.ts` (Postgres 18 limpo + API + preview pelo webServer)
- `python3 scripts/ci/check_gate_integrity.py`

## Riscos

- **Nome acessível duplicado**: manter `aria-label` apenas quando colapsado, como os demais itens.
- **Fluxo e2e**: DMs disparam fetch no `onMount`; esperar pelo heading/URL, não por dados semeados.
- **Regressão de nav**: inserção puramente aditiva; os quatro itens e o badge de notificações não são tocados.
- **Axe**: `/dms` já foi auditado no ciclo 146; qualquer achado novo bloqueia e deve ser tratado antes do fechamento.

## Fora de escopo

Backend/API/migration, realtime, não lidos, edição/exclusão, anexos, command palette e redesign do shell.
