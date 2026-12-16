# Bug — ID token sem claims de e-mail em provedores OIDC Core (2026-12-15)

## Sintoma (observado)

Login SSO em staging após #970/#971/#972/#973/#974: callback 503 com
`WARN id_token email is not verified email_verified=None` (log do
container, 2026-12-15T20:00Z). A troca de código e a verificação do ID
token funcionam; o claim `email_verified` simplesmente **não vem** no
ID token, embora o e-mail esteja verificado no console do provedor.

## Causa

Por padrão do OIDC Core, o Zitadel não inclui claims de
`profile`/`email` no ID token quando emite access token (documentação
do fornecedor: as duas saídas são o `userinfo_endpoint` ou o toggle
"User Info inside ID Token"). O toggle foi ligado no console sem efeito
observável na tentativa seguinte — e depender de toggle por-provedor
deixa o RP frágil para qualquer provedor equivalente.

## Comportamento preservado

- Gates de aceitação idênticos sobre as claims **mescladas**:
  `email_verified=false` explícito no ID token continua rejeitando
  (nunca sobrescrito pelo userinfo); `email` presente no ID token
  prevalece.
- Payload de userinfo para outro `sub` é ignorado integralmente;
  falhas de fetch só logam presença/status, nunca payloads.
