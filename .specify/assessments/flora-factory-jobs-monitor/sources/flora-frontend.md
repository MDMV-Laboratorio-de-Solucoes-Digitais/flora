# Source — eixo `flora-frontend`

- **Data**: 2026-12-19
- **Responsável**: subagente explore (read-only)
- **Objeto**: `flora/apps/frontend`
- **Pergunta decisória**: onde uma tela de monitoramento da fábrica se encaixa, que dados ela pode consumir e que restrições o frontend impõe.
- **Destino das NC**: NC-1 (fonte de dados/onde roda), NC-3 (single-user × multiusuário).

## Brief

### 1. Rotas

- `src/routes/(app)/+layout.svelte` é o shell autenticado: sidebar, header, guard
  `enforceAuth()` (redireciona a `/login`, `/change-password`, `/select-org`),
  conexão WS e carga de permissões em `$effect`.
- Grupos: `(app)` (channels, dms, files, notes, notifications, select-org,
  settings, tasks), `(auth)` (login, callback, change-password), `(marketing)`
  (landing), `demo`.
- **Não há** `+page.ts`/`+layout.ts`/load functions nem `ssr`/`prerender` em
  `src` — dados são buscados no cliente via stores/API.
- Nova tela em `(app)`: basta `src/routes/(app)/<nome>/+page.svelte`; entrada na
  sidebar é um `<Button variant="ghost" href="...">` em `(app)/+layout.svelte`
  (lucide `@lucide/svelte`) e chave em `src/lib/i18n/pt-BR.ts` (`nav.*`).

### 2. Camada de dados

- `src/lib/api/client.ts`: `ApiClient.request<T>()` injeta
  `Authorization: Bearer authState.token`, trata 401 (`authState.lockSession()`),
  lança `ApiError` (status, code, field); base `API_BASE_URL` de
  `window.__FLORA_CONFIG__` → `VITE_API_URL` → `http://localhost:3000`.
- Endpoints por domínio: `api/{dms,notes,notifications,permissions,roles}.ts`;
  tipagem em `src/lib/types/models.ts` + mappers `api/mappers.ts`.
- Estado com runes: classes em `src/lib/state/*.svelte.ts` (`$state` em campos,
  ex. `AuthState`, `PermissionStore`, `NotificationStore`, `TaskStore`).
- Tempo real: `src/lib/api/websocket.ts` (`WsClient`, `/api/v1/ws?token=`,
  reconexão com backoff, envelopes tipados). Não há polling/SSE; únicos
  `setTimeout` são debounce do `SearchBox` e reconexão WS.
- Erros: `try/catch` por página + `apiErrorMessage()` (`src/lib/i18n/index.ts`)
  renderizado em banner `role="alert"` (ex. `(app)/notifications/+page.svelte:154`).

### 3. UI reutilizável

- `src/lib/components/ui/`: alert, avatar, badge, button, card, dialog,
  dropdown-menu, input, label, scroll-area, skeleton (shadcn-svelte + bits-ui).
- **Não existem** table, tabs, tooltip. Tabs é feito à mão com
  `role="tablist"`/`aria-selected` em `components/landing/ProductPreview.svelte:144`.
- Listas/cards/kanban: `(app)/notifications/+page.svelte` (lista + empty state em
  `div` simples, badges de status), `components/tasks/KanbanBoard.svelte` (colunas,
  drag-and-drop + select acessível), `TaskFilter.svelte`.
- Tokens: `src/routes/layout.css` (CSS vars shadcn `--primary`, `--muted`,
  variante `.dark`, Tailwind v4 `@theme`).

### 4. Auth/tenant/org

- `src/lib/state/AuthState.svelte.ts`: token, `organizationId`, `workspaceId`
  persistidos em `localStorage` (`flora.auth.v1`); a org entra no token após
  `(app)/select-org/+page.svelte` (`authState.setOrganization(response.session_token, organization_id)`).
  `ApiClient` não envia header de org.
- Permissões: `PermissionStore` (`(app)/+layout.svelte:134-155`), chave
  `userId|organizationId`, `has('task:write')` etc. Guards ficam no layout +
  `onMount` de cada página.

### 5. Testes

- Vitest em `vite.config.ts`: projeto `client` (browser Playwright/chromium,
  `*.svelte.spec.ts`) e `server` (node, `*.test.ts`).
- Playwright `playwright.config.ts`: sobe `cargo run -p flora-api` +
  `npm run build && npm run preview` (:4173), `storageState` via
  `playwright/global-setup.ts`.
- axe: `@axe-core/playwright` com `WCAG_22_AA_TAGS` (`src/lib/utils/a11yAudit.ts`),
  ex. `tests/e2e/workspace-password-routes-a11y.e2e.ts`.
- Comandos (`package.json`): `npm run check`, `lint`, `test:unit`, `test:e2e`, `test`.

### 6. Encaixe da tela "jobs da dark factory" `[INF]`

- Encaixe natural: `src/routes/(app)/jobs/+page.svelte` + link na sidebar;
  `src/lib/api/jobs.ts`, tipos em `types/models.ts`, store
  `state/JobStore.svelte.ts`.
- Reusáveis: Badge (status), Card, Button, KanbanBoard (estágios), padrão
  lista/empty-state de notifications, WsClient para updates ao vivo,
  PermissionStore para gating.
- Restrição: não existe domínio "jobs/dark factory" neste frontend nem em
  `flora-api/src` (grep sem resultados); o conceito pertence ao
  MDMV-Autonoma em outro repo, e a integração Flora↔Autonoma é proibida por
  contrato (bridge só via `autonoma-plugin`) segundo o AGENTS.md do HQ.
  Se/como a tela consumiria isso: `[NV]`.
