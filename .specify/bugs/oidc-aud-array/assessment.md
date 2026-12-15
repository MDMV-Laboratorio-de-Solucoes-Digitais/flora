# Bug — ID token com `aud` em lista é rejeitado (2026-12-15)

## Sintoma (observado)

Após os fixes de client_id numérico (#970) e cookie cross-site (#971),
o login SSO em staging passou pela autorização no Zitadel e falhou no
callback com `exchange_failed`. Log do container (colado pelo operador):
`id_token verification failed error=JSON error: invalid type: sequence,
expected a string at line 1 column 89` (status 503 no callback).

## Causa

`IdTokenClaims.aud` era `String`. O spec OIDC permite `aud` como string
ou lista de strings, e o Zitadel emite **lista**. A desserialização para
a struct quebrava antes de qualquer validação — apesar de a checagem de
audiência real ser feita internamente pelo `jsonwebtoken`
(`validation.set_audience`), que aceita as duas formas. O campo `aud`
armazenado não é usado em nenhuma decisão posterior à decodificação.

## Comportamento preservado

- Tokens com `aud` string continuam verificando (fixtures existentes).
- Rejeição por emissor/audiência/nonce/signature inalterada (é do
  `jsonwebtoken`, não desta desserialização).
- Entradas fora de string/lista-de-strings continuam erro.
