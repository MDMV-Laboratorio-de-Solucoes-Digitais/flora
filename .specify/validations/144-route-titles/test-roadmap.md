# Test Roadmap - 144: Título por rota e mailto com destinatário

- **Escopo**: FR-001..FR-005.
- **Pré-condições**: `bun install` em `apps/frontend`; build de produção; preview `127.0.0.1:4173`; API+Postgres 18 para rotas autenticadas (sessão mintada).
- **Passos**:

| # | Ação | Esperado | Automatizável |
|---|---|---|---|
| 1 | `bun run check` | 0 errors / 0 warnings | sim |
| 2 | eslint dos arquivos alterados | limpo | sim |
| 3 | `test:unit --project server` | todos passam | sim |
| 4 | `bun run build` | ok | sim |
| 5 | Sonda: `/tasks` (pós-select-org) | `document.title` = "Tarefas · Flora" | sim |
| 6 | Sonda: SSR de 12 rotas (sem sessão) | um `<title>` correto por rota; navegação autenticada entre rotas coberta pelo smoke `seed-flow` | sim |
| 7 | Sonda: `/login` (deslogado) -> clicar "Voltar ao início" | título da landing | sim |
| 8 | Sonda: hrefs `mailto:` da landing | 4 com `contato@mdmv.com.br` | sim |
| 9 | Sonda: axe em `/` | sem violações | sim |
| 10 | Smoke `seed-flow` (e2e) | títulos validados | sim |

- **Rollback**: revert do merge em `dev`.
