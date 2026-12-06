# Shape - 165

- Install: `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1 npx skills add GoogleChrome/modern-web-guidance` na raiz da worktree → `.agents/skills/modern-web-guidance/` + `skills-lock.json` (diff conferido path a path antes de commitar).
- `apps/frontend/package.json`: `engines.node`, `browserslist: ["baseline widely available"]`.
- `apps/frontend/AGENTS.md` (novo): alvo Baseline em dois níveis, PM canônico por ambiente, telemetria off (dev/CI), limitação do legacy-scan em `:global()`.
- `apps/frontend/src/app.html`: `<meta name="color-scheme" content="light dark">`; `layout.css`: `color-scheme` em `:root`/`.dark` conforme a estrutura de tokens existente.
- Prova: scan pinado (JSON em /tmp, triagem no evidence), gates frontend, seed-flow local porta 3100.
