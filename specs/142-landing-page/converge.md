# Converge — 142: Landing pública da Flora e separação do login (`/login`) (append-only)

## 2026-12-02 — consolidação do trabalho herdado

- Herança: `feature/landing-page` (5 commits, autoria Luís Felipe Mesquita Granja) classificado `desconhecido` em ciclos anteriores e herdado por instrução explícita do SWE. Criado `feature/142-landing-page` a partir do mesmo histórico (commits preservados, sem reescrita) e mergeado `github/dev@b6aace9854` sem conflitos.
- `T001`/`T002` (herdados): 12 componentes em `apps/frontend/src/lib/components/landing/*`, rota `(marketing)/+page.svelte` (marketing em `/`) e login movido para `(auth)/login/+page.svelte`; guards, invalidação, logout e callback apontam para `/login`; tokens de tipografia/cor em `layout.css`.
- `T003` (esta sessão): gates frontend (`check` 0/0, `lint` limpo, `unit` 25/111, `build` ok); sonda focada em Chromium real 12/12 com capturas desktop/mobile e login; axe WCAG 2.2 AA sem achados; artefatos SDD (assessments, spec, tasks, analyze, test-roadmap, evidence, validate, release) e PR.
- Divergências: nenhum conflito de merge; nenhuma alteração de backend. A API não foi necessária para a sonda (a página de login degrada graciosamente sem `/bootstrap/status`), registrado em `evidence.md`.
