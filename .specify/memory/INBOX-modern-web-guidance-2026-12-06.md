# INBOX — Modern Web Guidance no Flora (2026-12-06)

**De:** sessão de assess `modern-web-guidance` (MDMV HQ)
**Para:** agente do repositório `projetos/flora` (SvelteKit 3 + Svelte 5 + Tailwind 4; frontend em Bun)
**Data:** 2026-12-06
**Tipo:** delegação de implementação (assessment `go` / `ADAPT`)

## Contexto

Decisão `ADAPT`: MWG por repositório, versão exata + lockfile, telemetria desligada, Baseline em dois níveis. Referência: `/home/luis/development/MDMV/.specify/assessments/modern-web-guidance/decision.md`.

Estado observado: branch `dev`, `github/dev`, **behind 5** `[EV] 2026-12-06`.

## Pedidos

1. **Pin + telemetria** (P1): instalar em `.agents/skills` com `skills-lock.json`; eliminar `@latest`; documentar `DISABLE_TELEMETRY=1`/`DO_NOT_TRACK=1` no CI e no ambiente de dev.
2. **Baseline e runtime** (P2): adicionar `engines.node` ao `apps/frontend/package.json` e `browserslist` (Widely available para fluxos centrais; Baseline 2024 para melhorias), com o alvo no `AGENTS.md`. Resolver ou documentar a inconsistência de package manager: `bun.lock`, `package-lock.json` e `Dockerfile` com `npm ci` no mesmo frontend.
3. **Corrigir achado verificado** (P3): `apps/frontend/src/app.html:17` (`dark-mode-toggle`). O script inline lê `flora.theme` e adiciona `.dark`, mas não há `color-scheme` em nenhum lugar da app. Adicionar `<meta name="color-scheme">` + `color-scheme` no CSS (light/dark) para sincronizar UI nativa e first paint.
4. **Nota de limitação**: o `legacy-scan` não cobre CSS dentro de `:global(...)` em Svelte (issue #3686). Não interpretar 0 achados nesses ficheiros como ausência de legado; manter `bun run check/lint/test`.
5. **Reexecutar** `legacy-scan` em `apps/frontend/` e os gates do frontend (check/lint/test/build/e2e) com o package manager canónico.

## Fronteira

Não afrouxar o gate axe/WCAG 2.2 AA. Não usar `@latest`. Não commitar segredos nem o cache do Bun.

## Critério de aceite

- Lockfile + versão exata; telemetria desligada.
- `engines.node` + `browserslist` + alvo no `AGENTS.md`.
- Inconsistência de package manager resolvida ou documentada.
- `app.html` com `color-scheme`; gate verde; scan reexecutado.
