# Decision — 142: Landing pública da Flora e separação do login (`/login`)

- **Slug**: `142-landing-page`
- **Decided**: 2026-12-02
- **Verdict**: go
- **Classificação**: `IMPLEMENTAÇÃO` (herdada; consolidação e fechamento por esta sessão).
- **Artifacts reviewed**: intake.md + código herdado + merge com `dev@b6aace9854`.

## Scorecard

| Critério | Rating | Justificativa |
|---|---|---|
| Problem validity | strong | `(marketing)/+page.svelte` e 12 componentes implementam a landing; o login foi movido para `(auth)/login` e os guards/redirects foram atualizados (`(app)/+layout.svelte`, `+layout.svelte`, `callback`). |
| Evidence strength | strong | Rotas conferidas no merge; nenhum `goto('/')` remanescente; âncoras `#produto/#recursos/#arquitetura/#escala/#licenca/#conteudo` existem; links externos com `rel="noopener noreferrer"`. |
| Value vs. inaction | strong | Superfície pública de aquisição (consumidor: decisor de PME) e separação limpa entre marketing e autenticação (consumidor: usuários existentes). |
| Feasibility / appetite | strong | Frontend-only; sem backend, migration ou dependência nova. |
| Strategic fit | strong | `OBJETIVO.md` P1 (consolidação/produto) e Constituição §IV (a11y, Svelte 5). |
| Risk posture | moderate | Reorganização de rota de entrada exige regressão zero nos redirecionamentos; coberto por gates frontend + sonda de navegador. |

## Escore do Bloco 5

Trabalho herdado: a prioridade do 0.1 (fechar pendência antes de feature nova) prevalece; escore aplicado `impacto 4 × confiança 5 × fechamento 4 × esforço⁻¹ 3 × risco⁻¹ 3 = 720/3125`.
`fechamento = 4`: encerra a pendência herdada e entrega a superfície pública, sem fechar capítulo do ROADMAP.

## If go — Handoff

- **In scope**: `apps/frontend/src/lib/components/landing/*` (12 componentes), `apps/frontend/src/routes/(marketing)/+page.svelte`, `apps/frontend/src/routes/(auth)/login/+page.svelte` (movida), guards/redirects em `(app)/+layout.svelte`, `+layout.svelte`, `(auth)/callback`, `layout.css` (tokens de tipografia/cor) e os ajustes de 2 linhas nas páginas do shell.
- **Out of scope**: i18n das copys de marketing (hardcoded pt-BR, decisão de produto), backend/analytics, SEO além de `<title>`/`description`, testes E2E completos na suíte (a sonda focada cobre o roteiro).
