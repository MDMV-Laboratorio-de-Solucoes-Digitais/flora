# Test Roadmap — 142: Landing pública da Flora e separação do login (`/login`)

- **Slug**: `142-landing-page` · **Data**: 2026-12-02
- **Escopo**: FR-001..FR-006 (`T001`–`T003`).
- **Pré-condições**: `bun install` em `apps/frontend`; preview do build (`npm run preview -- --port 4173`); API + Postgres 18 descartáveis para o estado de bootstrap do `/login` (opcional para a landing pública).
- **Superfícies**: UI (`/`, `/login`, viewport móvel) e CLI (gates frontend).
- **Rollback**: reverter o merge do PR; sem dados, migrations ou dependências.

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bun run check` | 0 erros / 0 warnings | sim |
| 2 | `bun run lint` | prettier + eslint limpos | sim |
| 3 | `bun run test:unit -- --run --project server` | todos verdes | sim |
| 4 | `bun run build` | build ok | sim |
| 5 | Abrir `/` (viewport desktop) | landing renderiza (hero, nav, seções, footer), `<title>` próprio, skip link | sim (sonda) |
| 6 | Abrir `/` (viewport móvel, menu) | menu abre/fecha, sem overflow horizontal | sim (sonda) |
| 7 | Abrir `/login` | formulário de login/bootstrap e link “Voltar ao início” → `/` | sim (sonda) |
| 8 | Abrir `/login?error=state_mismatch` | mensagem de erro de SSO visível (`error.ssoFailed`) | sim (sonda) |
| 9 | Auditoria axe WCAG 2.2 AA em `/` e `/login` | `0` violações | sim (sonda) |
| 10 | Acessar `/tasks` sem sessão | redireciona para `/login` (não para `/`) | sim (sonda) |
| 11 | Capturas desktop/mobile em `.specify/validations/142-landing-page/captures/` | PNGs íntegros | sim (sonda) |

- **Capturas**: passos 5–10 geram PNG; saídas de terminal dos passos 1–4 vão em `evidence.md`.
