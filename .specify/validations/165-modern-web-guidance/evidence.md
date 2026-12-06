# Evidence - 165 modern web guidance

Data: 2026-12-06. Worktree: `.specify/queue/worktrees/165-modern-web-guidance` a partir de `github/dev@24377d861`.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| S0 pin | `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1 npx --yes skills@1.7.4 add GoogleChrome/modern-web-guidance` | `Installation complete`; 2 skills instaladas (`chrome-extensions`, `modern-web-guidance`); `skills-lock.json` v1 com `computedHash` para ambas | PASS |
| S0 escopo | `.gitignore`: exceção só para `.agents/skills/modern-web-guidance/`; lockfile reduzido à entrada MWG | `git check-ignore`: MWG não ignorado; `chrome-extensions` ignorado; lockfile = `{"modern-web-guidance": …}` | PASS |
| S1 restore | contagem/estrutura da skill pinada | 215 arquivos, `SKILL.md` + 17 diretórios de guides, 2,5 MB; `computedHash cfe7f24e…` é hash da pasta (não do SKILL.md — `sha256 5c22f24b…`); não afirmada igualdade entre eles | PASS (estrutura conferida; restore em checkout limpo [NV]) |
| S2 gates | `bun run check`; `bun run lint`; `bun run test:unit -- --run --project server`; `bun run build` | check 0/0; lint exit 0; unit 27 files/130 tests; build exit 0 | PASS |
| S3 scan | `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1 npx --yes modern-web-guidance@1.0.3 legacy-scan apps/frontend --json` | exit 0; 148 arquivos, 38 guides/52 regras, `totalFindings=1` (`dark-mode-toggle` em `src/app.html:17`) | PASS |
| S3 triagem | rubrica `dropWhen` do próprio guia | O achado é **falso positivo pós-fix**: `app.html` agora tem `<meta name="color-scheme" content="light dark">` e o CSS declara `color-scheme` (light/dark). A rubrica dropWhen diz explicitamente que o código já atualizando a meta deve ser descartado; o scanner determinístico só viu a linha do `classList.add`. Zero achados não triados. | PASS |
| S4 e2e | seed-flow local porta 3100 (DB `flora`, envs de telemetria off) | `2 passed (5.1m)` — setup + smoke; 23/23 audits WCAG sem achados, claro/escuro | PASS |
| S5 CI | CI remota do PR #596 no head `837cb7d3c` | required SUCCESS (frontend-build, rust-build, db-tests, dependency-review), e2e-browser SUCCESS, CLEAN — comentário no PR #596 | PASS | terminal/gh |

Honestidade: `legacy-scan` tem ponto cego em CSS dentro de `:global(...)` (issue #3686) — documentado em `apps/frontend/AGENTS.md`; 0 achados nesses trechos não implica ausência de legado. Pin é por hash de lockfile (upstream sem semver/tag), não versão declarada.

## ACR round 1 (2026-12-06)

Veredito: **no merge blockers — C0/H0/M2/L3**. Revisor independente replicou o `computeSkillFolderHash` da CLI 1.7.4 e confirmou `cfe7f24e…` = hash de todos os 215 arquivos; browserslist `baseline widely available` válido em 4.28.8 (110 targets); `check_deploy_workflows.py` PASS; `color-scheme` casa com o tema sem flash na build de produção.

| Achado | Disposição |
|---|---|
| M-1: `experimental_install` não verifica o hash (re-busca HEAD upstream) e o lockfile não contém ref | Redação corrigida em `apps/frontend/AGENTS.md` e `decision.md`: o pin reproduzível é o corpus versionado no git; o hash é só detecção de drift. |
| M-2: lockfiles não regenerados após `engines`/`browserslist` | `bun install` reexecutado: "Checked 277 installs … (no changes)" — os campos não alteram a árvore de dependências, então nenhuma atualização de lockfile é necessária; registrado aqui. `npm ci --dry-run` e `bun install --frozen-lockfile` aceitos pelo revisor. |
| L-3: flash de scrollbar em Vite dev com OS theme diferente | Aceito; produção (CSS render-blocking) verificada. |
| L-4: AGENTS raiz stale ("sem engines") | Fora de escopo por decisão (spec non-goal), registrado como drift. |
| L-5: env de telemetria só no job frontend-build | Aceito; nenhum job atual invoca MWG; futuro job deve herdar. |
