# Evidence — 148: Mensagens diretas na navegação autenticada

**Data/hora**: 2026-12-03 (UTC) · **Base**: `origin/dev@7b975f2b9a` · **Branch**: `feature/148-dms-navigation` · **Worktree**: `.specify/queue/worktrees/148-dms-navigation`.

**Ambiente local**: Rust `1.100.0` (pin do repo/CI: `1.98.1`), PostgreSQL `18.7` em container isolado `127.0.0.1:55432`, API em `127.0.0.1:3000`, preview em `127.0.0.1:4180`. A porta 4173 estava ocupada por outro workspace; o preview foi movido para 4180. O `static/config.js` versionado aponta para `http://localhost:3000` (default de dev), então a API foi mantida em 3000. Config temporária de Playwright em `apps/frontend/node_modules/.flora-148/playwright.config.mjs` (ignorada pelo git, não commitada).

| # | Ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `bun run check` | `COMPLETED 4920 FILES 0 ERRORS 0 WARNINGS` | PASS | — |
| 2 | `bun run lint` | `All matched files use Prettier code style!`; ESLint `No issues found` | PASS | — |
| 3 | `bun run test:unit -- --run --project server` | `26 passed (26)` arquivos, `117 passed (117)` testes | PASS | — |
| 4 | `bun run build` | SSR e client concluídos; adapter-node `done` | PASS | — |
| 5 | Playwright alvo (`seed.setup`, `search.e2e` ×2, `seed-flow.e2e`) | **4 passed (2.8m)**; setup `295ms`; seed-flow `1.8m` | PASS | — |
| 5a | Passo DMs do `seed-flow` | link "Mensagens diretas" visível, `href="/dms"`, sem `aria-label` redundante expandido, clique navega, H1 visível; colapso mantém nome acessível e a captura `04b` registra o estado colapsado; navegação client-side `/tasks -> /dms` funciona com a sidebar colapsada | PASS | `04-dms-sidebar.png`, `04b-dms-sidebar-collapsed.png`, `05-dms-page.png`, `13-sidebar-collapsed.png` |
| 5b | `auditAccessibility(page, '/dms')` | `WCAG 2.2 AA em /dms: sem achados` (executado duas vezes, incluindo dark mode no fluxo existente) | PASS | — |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | `gate-integrity: PASS`; 12 legs / 107 contratos | PASS | — |
| 7 | `python3 scripts/ci/check_deploy_workflows.py` | `deploy-workflows: PASS` | PASS | — |
| 8 | `cargo fmt --all -- --check` | exit 0 | PASS | — |
| 9 | Diff de escopo | somente `+layout.svelte` e `seed-flow.e2e.ts`; nenhum arquivo Rust/API/migration/i18n | PASS | — |

## Notas de execução

- O smoke usa o seed determinístico (`dev-seed.sql` + `scripts/dev-smoke-session.sql`) e o minter `flora-mint-session`; a API aplica as migrações no boot.
- O `cargo run -p flora-api` mantém o lock global do cargo enquanto o binário roda; para evitar deadlock local com o `cargo run` do minter, foi usado um wrapper local que executa o binário pré-compilado do minter. Isso é harness local, não alteração de produto/CI.
- A evidência visual é versionada apenas para os quatro captures desta fatia; os demais screenshots gerados pelo smoke foram descartados para não duplicar artefatos de ciclos anteriores.
- **[NV]**: CI remoto no head do PR, ACR independente, promoção `dev -> main` e deploy em produção.
