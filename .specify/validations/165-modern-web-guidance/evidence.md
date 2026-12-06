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
| S5 CI | required + e2e no head exato do PR | `[NV]` até o PR | PENDENTE |

Honestidade: `legacy-scan` tem ponto cego em CSS dentro de `:global(...)` (issue #3686) — documentado em `apps/frontend/AGENTS.md`; 0 achados nesses trechos não implica ausência de legado. Pin é por hash de lockfile (upstream sem semver/tag), não versão declarada.
