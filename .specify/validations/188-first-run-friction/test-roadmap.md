# Test Roadmap — 188 first-run friction

Escopo: FR-001…FR-006 (`specs/188-first-run-friction/spec.md`). Superfícies: frontend Svelte 5 (tema, select-org, settings/membros), API inalterada como suporte. Venue de captura: **headless** (Playwright/Chromium headless, viewport Desktop Chrome 1280×720, servidores locais do próprio worktree, porta estrita 4173/3000 — `reuseExistingServer` não usado como evidência de captura pareada).

Pré-condições: PostgreSQL 18 em `127.0.0.1:5432` (db `flora`), `FLORA_DATABASE__POSTGRES_URL`/`DATABASE_URL` apontando para ele; seed E2E aplicado pelo setup do Playwright.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Unitários theme/members/organizations (`--project server`) | matriz tema `system`×salvo×mídia verde; helper de org única; conflito de conta detectado só criando | sim |
| 2 | `svelte-check` + ESLint/Prettier + build | 0 erros; build adapter-node ok | sim |
| 3 | E2E `seed-flow` (novo head) | fluxo completo verde incl. passo 10b: 409 → erro `#member-submit-error` visível/focado → reuso → 201; axe sem achados | sim |
| 4 | Captura pareada tema: contexto `colorScheme: dark` sem `flora.theme`, abrir `/settings` | baseline (2b5eb8d85): claro, 2 botões; head novo: escuro, 3 botões com Sistema pressionado | sim (script headless) |
| 5 | Captura pareada erro de membro: repetir o conflito da Carol e capturar a seção | baseline: erro no topo da seção; head novo: erro dentro do form acima do botão + ação de reuso | sim (script headless) |
| 6 | Org única: usuário local com exatamente 1 organização (SQL+mint locais), login → `/select-org` | baseline: tela com botão; head novo: entra em `/tasks` sem clique; 0/≥2 intactos (E2E passo 1) | sim (script headless) |
| 7 | Gates Rust do repo (fmt/clippy/deny/build/test/oracle) | todos exit 0; pisos 138 intactos | sim |

Rollback: revert do merge em `dev` (sem migration/contrato envolvido; `flora.theme` com valor `system` em bases antigas volta a ser ignorado → claro, comportamento anterior).
