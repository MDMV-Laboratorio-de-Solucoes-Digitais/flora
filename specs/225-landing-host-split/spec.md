# Spec 225 — host-split da landing: pública em flora.mdmv.com.br, login direto no qzz.io

Assessment: `.specify/assessments/landing-flora-mdmv-com-br/` (decision `Verdict: go`, Option 2 — mesmo build, dois domínios).

## Objetivo
A raiz servida pelo app web decide pelo host: no host público `flora.mdmv.com.br` serve a landing atual; nos hosts internos `*.mdmv.qzz.io` a raiz redireciona para `/login`. Os CTAs "Entrar" da landing apontam para o login absoluto interno quando a página é servida no host público.

## Requisitos
- FR-001: helper puro `hostRouting` (`$lib/hostRouting`): `isInternalWorkHost(hostname)` = hostname (normalizado p/ minúsculas, sem ponto final de FQDN) termina em `.mdmv.qzz.io`; `PUBLIC_LANDING_HOST = 'flora.mdmv.com.br'`; `INTERNAL_LOGIN_URL = 'https://flora.mdmv.qzz.io/login'`; `loginHref(hostname)` = URL absoluta interna no host público, `/login` nos demais; `rootRedirectTarget(hostname, pathname)` = `/login` somente quando pathname é exatamente `/` em host interno, senão `null`.
- FR-002: `hooks.server.ts`: `handle` intercepta apenas `GET`/`HEAD` com `rootRedirectTarget != null` e responde `302` para o alvo; todo o restante segue `resolve(event)` inalterado. Navegação SPA para `/` (sem request de documento) é reconduzida pela guarda client-side na rota marketing (`location.assign('/login')`) — correção pós-ACR r1, registrada no converge.
- FR-003: CTAs "Entrar" (`SiteNav` desktop+mobile, `SiteFooter`) usam `loginHref(page.url.hostname)` em vez do literal `/login`.
- FR-004: testes unitários (projeto `server`) do helper: host interno prod/staging redireciona a raiz; host público/localhost/apex não redireciona; `/login` e `/callback` nunca redirecionam; `loginHref` público = absoluto interno, demais = relativo.
- FR-005: runbook de deploy (`docs/governance/deploy-coolify-cloudflare.md`) registra o segundo domínio no app web de produção e o DNS/TLS como ato do operador (AC-1 do assess).

## Critérios de aceite
- `bun run check && bun run lint && bun run test:unit -- --run --project server && bun run build` verdes em `apps/frontend`.
- Preview local real: `Host: flora.mdmv.qzz.io` em `/` → 302 p/ `/login`; `Host: flora.mdmv.com.br` em `/` → 200 com a landing e CTA "Entrar" absoluto; `/callback` e `/login` intactos nos dois hosts.
- Capturas antes/depois versionadas em `.specify/validations/225-landing-host-split/captures/` e embutidas no corpo do PR via URL raw absoluta do head branch (regra cycle 218).
- Nenhum arquivo Rust, migration, lockfile ou piso tocado; oráculo de gates inalterado.

## Não-objetivos
Conteúdo novo da landing; site estático separado; mudar API/staging/redirect URIs OIDC; registrar o domínio (DNS/TLS é ato do operador no painel — NC-1 herdada `[NV]`); redirects 301 de SEO além da raiz.

## Preservado (declarado)
Fora da raiz, comportamento byte-idêntico em qualquer host (`/login`, `/callback`, rotas `(app)`, assets); localhost/preview continuam servindo a landing; login OIDC/local em qzz.io inalterado porque a origem de callback não muda.
