# Bug — cookie de state OIDC não atravessa a origem web→API (2026-12-15)

## Sintoma (observado)

Login SSO em staging: o operador autentica no Zitadel e volta para
`https://flora-staging-web.mdmv.qzz.io/login?error=exchange_failed`.
Antes disso, `GET /api/v1/auth/login` respondia 200 com
`authorization_url` correta `[EV]` por curl — a falha é no callback.

## Causa

O cookie `flora_oidc_state` era emitido com `SameSite=Lax`. Em deployments
split-origin sob sufixo público (`qzz.io` consta na Public Suffix List —
linha 13163 consultada em 2026-12-15), web (`flora-staging-web.…`) e API
(`flora-staging.…`) são **sites diferentes** para o navegador; o fetch
cross-site do callback não envia cookies `Lax`. O handler consome a
transação e rejeita por cookie ausente/divergente antes da troca de código
(`routes/auth.rs` callback) — o frontend mapeia qualquer erro do exchange
para `exchange_failed`.

## Comportamento preservado

- HTTP (dev local): `SameSite=Lax` sem `Secure`, comportamento atual.
- HTTPS: `SameSite=None; Secure` — valor continua aleatório, `HttpOnly`,
  TTL 600s, transação single-use no servidor; o cookie limpo espelha os
  mesmos atributos para apagar no browser cross-site.
