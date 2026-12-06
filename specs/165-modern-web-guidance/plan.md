# Plan - 165

## Âncora

- Base: `github/dev@24377d861`. Decisão-fonte: HQ `.specify/assessments/modern-web-guidance/decision.md` (`go`/`ADAPT`).
- Concorrência: 3 sessões `impl/*` ativas (dirty: `AGENTS.md` raiz, `rust.yml`, `.env.example` raiz, auth/tenant). Este ciclo não toca nesses paths.

## Passos

1. **Pin**: com telemetria off exportada antes de tudo, `npx skills add GoogleChrome/modern-web-guidance` na raiz da worktree; conferir diff (só `.agents/skills/modern-web-guidance/` + `skills-lock.json`); registrar tamanho/estrutura.
2. **Telemetria**: documentar em `apps/frontend/AGENTS.md` (novo); aplicar env no job `frontend-build` de `ci.yml` apenas se o arquivo estiver limpo nas sessões ativas (conferir na hora).
3. **Baseline/PM**: `engines.node: >=22.20.0` + `browserslist: ["baseline widely available"]` no `package.json`; dois níveis + PM por ambiente no AGENTS de frontend. Validar `npm ci` mental/engine-strict com Node 22 atual (Docker `node:22-alpine`).
4. **color-scheme**: meta no `app.html` + regras `:root`/`.dark` no `layout.css` (seguir a estrutura de tokens existente).
5. **Scan**: `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1 npx -y modern-web-guidance@1.0.3 legacy-scan apps/frontend --json` → triagem no evidence (corrigir só o que já está no escopo; demais achados viram backlog nomeado).

## Riscos

- `skills add` pode gerar paths além do esperado → conferir `git status` antes de commitar; qualquer excesso é removido/revertido.
- Egress de rede para github/npm na primeira vez (documentado; scan depois é offline).
- `engines` com `engine-strict=true` no Docker: validar sintaxe do range contra o Node do CI local (v22.23.1) e `node:22-alpine`.
