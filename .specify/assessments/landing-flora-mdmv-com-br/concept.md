# Shape — 230 landing em flora.mdmv.com.br

## Option 1 — Não fazer nada
Appetite: `small` (zero). Landing continua na raiz do host interno; domínio público segue inexistente. Rejeitada: é exatamente o pedido em contrário.

## Option 2 — Host-split no mesmo build (recommended)
O mesmo app web ganha o segundo domínio no Coolify; a rota raiz passa a decidir pelo host: em `flora.mdmv.com.br` serve a landing atual; em `flora.mdmv.qzz.io` redireciona para `/login`. CTAs da landing apontam para o login absoluto em qzz.io. DNS+TLS do novo domínio são ato do operador no painel/registrador. Appetite: `small` (budget: ajuste na rota raiz + config de domínio; conteúdo intocado).
- Trade-offs: comportamento por host dentro do mesmo build (precisa de cuidado para não vazar a decisão para SSR/hidratação — validar no specify).
- Rabbit holes: loop de redirect se a decisão for client-side mal feita; cache do CDN entre hosts.
- O que derruba: se o app não aceitar segundo domínio no plano/painel atual (A1) — aí Option 3.

**Recommended option:** Option 2 — mesmo build, dois domínios, raiz ciente do host.

## Option 3 — Site estático separado só para a landing
Extrair a landing para um app estático próprio (novo app no Coolify servindo cópia/extração do marketing), e a raiz do app principal redireciona para `/login`. Appetite: `medium`. Duplica build/manutenção do mesmo conteúdo; só se o Option 2 esbarrar em limite real do painel.

## Fora do shape (Out of scope da recomendada)
Novo conteúdo/design da landing; mudar API/staging; redirects 301 de SEO além da raiz; registrar/migrar o domínio raiz mdmv.com.br.

## Assumptions to Validate
- A1: o app web aceita o segundo domínio no painel (prova no painel; `[INF]` do produto).
- A2: a decisão por host na raiz não interfere em `/callback`, `(app)` nem no SSR do adapter-node.
- A3: DNS do .com.br é controlável pelo operador e apontável ao host (destino `[NV]` até a conexão).
