# Research - 148: Mensagens diretas na navegação autenticada

- **Pesquisa externa**: não necessária. A mudança reusa markup, ícones e testes locais; nenhuma decisão depende de documentação externa ou serviço.

## Evidência local

- **Sidebar**: `apps/frontend/src/routes/(app)/+layout.svelte:154-196` — quatro `Button` com `href`, `aria-label={isSidebarOpen ? undefined : t[...]}` e `<span>` condicional; `isSidebarOpen = $state(true)` na linha 43. O bloco de Notificações tem badge e label derivado (linhas 36-40, 182-196).
- **Ícones**: imports de `@lucide/svelte` nas linhas 12-22 (`Menu`, `Bell`, `Hash`, `CheckSquare`, `Files`, ...). `MessageCircle` não é usado hoje no arquivo, mas é o ícone canônico de mensagens na biblioteca.
- **i18n**: `apps/frontend/src/lib/i18n/pt-BR.ts:79` — `'nav.directMessages': 'Mensagens diretas'`; `dms.title` na linha 137. Nenhuma chave nova é necessária.
- **Rota/tela**: `apps/frontend/src/routes/(app)/dms/+page.svelte:202` define `<title>Mensagens diretas · Flora</title>` e a linha 206 o `<h1>` com `t['dms.title']`; guards em 189-196 redirecionam para `/login`/`/select-org`.
- **Guard do shell**: `(app)/+layout.svelte:45-56` (`enforceAuth`) já cobre qualquer rota do grupo, inclusive `/dms`; a mudança não toca autenticação.
- **E2E**: `apps/frontend/tests/e2e/seed-flow.e2e.ts:49-57` define `auditAccessibility` (axe, tags WCAG 2.2 AA, falha em achados); o fluxo seleciona org, cai em `/tasks` e audita (85-88), depois vai a `/channels` e audita (91-96). O ponto natural de inserção é entre as linhas 88 e 90.
- **Comandos**: `apps/frontend/package.json:8,11,13,15` (`build`, `check`, `lint`, `test:unit`); `test:e2e` usa Playwright com webServer (`apps/frontend/playwright.config.ts:36-52`); CI e2e com Postgres 18 em `.github/workflows/rust.yml:157-233`; piso de contratos DB em `scripts/ci/check_gate_integrity.py:42-45` (não afetado).
- **Versão**: `.specify/releases/146-dms/release.md:3` registra `0.26.3 -> 0.26.4`; o próximo patch é `0.26.5`.

## Alternativas

1. **Item de sidebar** — menor superfície, reusa o padrão visual/acessível e o smoke existente. **Escolhida**.
2. **Command palette global** — exigiria componente, atalho, busca e testes novos; não resolve descoberta no shell.
3. **Não fazer** — mantém a rota inalcançável e o padrão de navegação incompleto.

## Riscos técnicos

- **Regressão de acessibilidade**: item colapsado sem nome acessível; mitigado copiando o padrão `aria-label` condicional e auditando `/dms`.
- **E2E instável**: DMs carregam via API após navegação; o teste deve esperar o heading e não depender de dados semeados além dos já existentes.
- **Escopo**: qualquer mudança de backend/contrato é desnecessária; não há migration.
