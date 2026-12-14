# Plan 225 — host-split da landing

Base `github/dev` fresca no ato da branch. Assessment: `.specify/assessments/landing-flora-mdmv-com-br/` (`Verdict: go`, Option 2).

1. **Helper** (`apps/frontend/src/lib/hostRouting.ts`): constantes `PUBLIC_LANDING_HOST`/`INTERNAL_LOGIN_URL`; predicados puros `isInternalWorkHost`, `loginHref`, `rootRedirectTarget` (normalização lowercase; raiz = pathname exatamente `/`).
2. **Hook** (`apps/frontend/src/hooks.server.ts`): `handle` com interceptação mínima (só GET + alvo não-nulo → 302); resto `resolve(event)`.
3. **CTAs** (`SiteNav.svelte`, `SiteFooter.svelte`): `page` de `$app/state`; `loginHref(page.url.hostname)` nos 3 links "Entrar" (2 nav + 1 footer).
4. **Testes** (`apps/frontend/tests/unit/hostRouting.test.ts`, projeto `server`): matriz host × pathname × loginHref.
5. **Provas**: check/lint/unit/build no frontend; preview local com `Host:` falsificado p/ os dois domínios (302 vs 200+CTA); capturas antes (prod qzz.io viva) /depois (preview do worktree) em `captures/`; oráculo local; PR com tríade + screenshots embutidos.
6. **Runbook**: seção no `deploy-coolify-cloudflare.md` — adicionar `flora.mdmv.com.br` como domínio do app web de produção (DNS do operador → host Coolify; Traefik emite TLS).

Rollback: reverter o PR (a raiz volta a servir a landing em qualquer host; o segundo domínio no painel fica inerte) ou remover o domínio no painel.
