# Research — 196 axe nas rotas de senha

Fontes primárias (código em dev@a6b9eb620, 2026-12-11):

- Padrão do gate: `seed-flow.e2e.ts::auditAccessibility` — `AxeBuilder` com `WCAG_22_AA_TAGS` de `src/lib/utils/a11yAudit.ts`, `settleAnimations` antes (transições de 150ms poluem contraste, ciclo 164), `summarizeWcagAudit` + `expect(findings).toEqual([])` + anotação `wcag-axe`.
- Setup: `seed.setup.ts` aplica `dev-seed.sql` + `dev-smoke-session.sql` via psql (db `flora`) e minta o `storageState` (alice) com `flora-mint-session`; o chromium project consome `playwright/.auth/alice.json`.
- Arranjo de estado sem backend novo: fundir campos no `flora.auth.v1` do storageState via `page.evaluate` (`hasPendingPasswordChange:true` p/ a forçada; `authMethod:'password'` p/ settings) e recarregar — o `AuthState` relê o storage no boot. Token continua o mintado real.
- Escopo do axe em settings: `.include('section[aria-labelledby="settings-password-title"]')` limita a varredura à seção nova (o resto da página já é auditado no seed-flow).
- O job `e2e-browser` é advisory no CI; a prova local é a execução do spec novo (receita: API+preview locais reutilizados pelo webServer, PG18 descartável, PGPORT p/ o psql do setup).
