# Define - 165

- **Escopo**: pin MWG em `.agents/skills` + `skills-lock.json`; telemetria off documentada (AGENTS de frontend + env do job `frontend-build` se limpo); `engines.node >=22.20.0` + `browserslist` (baseline widely available como piso; Baseline 2024 para melhorias com `@supports`, documentado); PM: documentar Bun (CI/dev) + `npm ci` (Docker, lockfile sincronizado); `color-scheme` (meta + CSS light/dark); re-scan pinado + gates + seed-flow.
- **Fora de escopo**: gate de CI com legacy-scan (decisão AVOID), labels/crate de métricas, mexer em `rust.yml`/AGENTS raiz (sessões ativas), traduzir corpus, polyfills.
