# Define — 230 landing em flora.mdmv.com.br

## Inputs used
intake.md · research.md (fetch vivo + rotas + DNS) · runbook de deploy (Coolify/Traefik)

## Problem statement

A vitrine pública do Flora Workspace (landing) e a porta de entrada do workspace interno de trabalho ocupam hoje o mesmo endereço: quem acessa flora.mdmv.qzz.io na raiz vê a landing pública, e o login é um caminho dentro dela. O endereço público da marca (flora.mdmv.com.br) não existe (não resolve), e o endereço de trabalho carrega uma página pública que não pertence ao ambiente interno.

## Affected users & stakeholders
- Visitante público: deve encontrar a landing no endereço público da marca.
- Equipe MDMV: deve cair direto no login de trabalho ao abrir o endereço interno.
- Operador: DNS/TLS do novo subdomínio e segundo domínio no app do Coolify.

## Evidence of problem (research)
- Landing servida em `/` de flora.mdmv.qzz.io `[EV]` (fetch vivo).
- `flora.mdmv.com.br` não resolve `[EV]` (DNS lookup falhou).

## Goals
- `https://flora.mdmv.com.br/` serve a landing pública atual (mesmo conteúdo/build).
- `https://flora.mdmv.qzz.io/` redireciona (ou serve) o login interno — nenhum outro caminho muda (callback OIDC, `(app)`, assets).
- CTAs da landing levam ao login absoluto em qzz.io.

## Non-Goals
- Criar site/conteúdo novo para a landing (é a mesma página, novo endereço).
- Mudar o domínio da API, de staging ou os redirect URIs OIDC existentes.
- SEO/redirects 301 da landing antiga além do redirect raiz→login no host interno.

## Success metrics
- `curl -I https://flora.mdmv.com.br/` 200 com a landing; `curl -I https://flora.mdmv.qzz.io/` redirect para `/login` (ou login servido).
- Login OIDC/local em qzz.io inalterado (`/callback` intacto); suíte frontend verde.
- Inventário Coolify mostra os dois domínios no app web de produção.

## Cost of Inaction
Lista pública e porta interna continuam acopladas no mesmo endereço; o domínio público da marca segue sem responder.

## Constraints
- DNS do .com.br controlado pelo operador (provedor `[NV]`); TLS via Traefik/Coolify após o DNS apontar.
- Um build só: a separação é por host/domínio, não por codebase.
- ADR-0002 (Tauri deferido) e o runbook de deploy seguem valendo.

## "Pronto parece"
Visitante em flora.mdmv.com.br vê a landing conhecida e clica Entrar caindo no login interno; equipe abre flora.mdmv.qzz.io e cai direto no login, sem ver a landing. NC-1 (DNS) herdada como ato do operador; NC-2/NC-3 resolvidas no desenho.
