# Research — 230 landing em flora.mdmv.com.br

**Evidence confidence (overall): high**

Pergunta decisória: que evidência separa `go` (host-split no mesmo build) de `needs-clarification` (domínio/roteamento indefinidos)? Critério de parada: landing viva + rotas + DNS verificados `[EV]`; restante é ato DNS/painel do operador.

## Camada por eixo (rota curta)
- Eixo único `superficie-publica-atual` — orquestrador sequencial. Destino dos NCs: NC-1 segue `[NV]` (provider DNS do .com.br não verificado — ato do operador); NC-2 respondida pelo shape (mesmo build, recomendado); NC-3 respondida no desenho (CTA absoluto p/ login qzz.io).

## Registro de claims
| ID | Afirmação | Selo | Destino |
|---|---|---|---|
| C1 | A raiz de https://flora.mdmv.qzz.io serve hoje a landing pública ("Flora Workspace — código aberto para a sua empresa", H1 "Cresça sem pedir licença.") | `[EV]` fetch vivo 2026-12-13 (HTTP 200) | Carregante |
| C2 | A landing é a rota marketing `/` do frontend (`(marketing)/+page.svelte` + componentes `landing/*`); login vive em `(auth)/login` | `[EV-local]` árvore de rotas | Carregante |
| C3 | `flora.mdmv.com.br` não resolve (DNS lookup falhou; HTTP 000) | `[EV]` curl/getent 2026-12-13 | Carregante — NC-1 |
| C4 | O app web de produção é servido pelo Coolify com domínio qzz.io (Traefik); múltiplos domínios por app são o mecanismo padrão do Coolify | `[INF]` (comportamento do produto; painel é a prova final) | Não-carregante p/ o go do desenho |
| C5 | Redirect URIs OIDC do login usam a origem qzz.io (`/callback`) — intocados se o login continuar em qzz.io | `[EV-local]` (auth)/callback + config; `[INF]` wiring | Carregante p/ não-regressão |

## Users & Demand
Visitante público (landing) vs equipe MDMV (login interno diário). O pedido separa as duas superfícies por endereço — demanda declarada do operador, coerente com o uso (qzz.io já é o host de trabalho; .com.br é o domínio público da marca).

## Prior Art
O repo já separa rotas `(marketing)` × `(auth)` × `(app)`; a landing é componente do mesmo build SvelteKit. Nenhuma infra de segundo site existe hoje.

## Market & Context
Domínio .com.br próprio (mdmv.com.br) vs subdomínio de zona delegada (qzz.io): mover a vitrine pública para o domínio principal da marca é a motivação implícita do pedido `[INF]`.

## Data & Constraints
- DNS/TLS do novo subdomínio: ato do operador (provedor do .com.br `[NV]`); Coolify/Traefik emite certificado quando o DNS apontar.
- Raiz do qzz.io deve redirecionar para `/login` (evitar loop: só na raiz, só nesse host).
- CTAs "Entrar" da landing devem ir ao login absoluto `https://flora.mdmv.qzz.io/login`.

## Evidence Against the Idea
Contra separar: dois hosts para o mesmo build adicionam superfície DNS/TLS e o redirect na raiz do qzz.io quebra links externos antigos que apontavam para a landing no qzz.io (aceito pelo pedido: qzz.io é interno). A favor: é exatamente a separação pedida, com custo de código mínimo (rota raiz ciente do host).

## Gaps & Open Questions
- NC-1 `[NV]`: provedor DNS do mdmv.com.br e destino (IP/CNAME do host Coolify) — ato do operador, não bloqueia o desenho.
- A1: o app aceita segundo domínio no painel (provar no painel; `[INF]` produto).
- A2: comportamento de redirect na raiz não pode afetar `/callback` nem rotas `(app)` — escopo só da rota `/` no host interno.

## Sources
- Fetch vivo https://flora.mdmv.qzz.io/ (2026-12-13); `apps/frontend/src/routes/(marketing)/+page.svelte`, `(auth)/callback/+page.svelte`; DNS lookup de flora.mdmv.com.br (falhou).
