# Intake - 165 modern web guidance

- **Origem (herança)**: delegação `INBOX-modern-web-guidance-2026-12-06.md` da sessão de assess do HQ (decisão `go`/`ADAPT` em `/home/luis/development/MDMV/.specify/assessments/modern-web-guidance/decision.md`). Registrada como `inherited_from` no ledger.
- **Pedidos**: (1) pin do MWG por repo com lockfile + telemetria off; (2) `engines.node` + `browserslist` + alvo documentado, resolvendo/documentando o PM duplo; (3) `color-scheme` no `app.html`/CSS (achado do piloto); (4) nota da limitação do `legacy-scan` em `:global()`; (5) reexecutar scan + gates com o PM canônico.
- **Fronteira**: sem afrouxar WCAG, sem `@latest`, sem segredos/cache de Bun commitados.
- **Concorrência**: 3 sessões `impl/*` ativas em outras worktrees (paths sujos mapeados em 2026-12-06); este ciclo evita `AGENTS.md` raiz, `rust.yml` e `.env.example` raiz — alvo em `apps/frontend/AGENTS.md` (novo).
