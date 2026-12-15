# Diagnóstico — retornos silenciosos restantes no caminho OIDC (2026-12-15)

## Sintoma (observado)

Após o fix de `aud` em lista (#972) e os warns de claims (#973), o login
SSO em staging continuou `exchange_failed`. O log do callback (503, sem
WARN de verificação) não distinguia os ramos ainda silenciosos.

## Varredura (antes do fix)

Retornos `Error::OidcProvider` sem `warn!` em `flora-api/src/oidc.rs`:
endpoint ausente na discovery (`require_endpoint`), header sem `kid`,
`kid` fora do JWKS, JWK simétrico, algoritmo fora da allowlist,
algoritmo divergente do declarado no JWK, userinfo/scheme de endpoint,
issuer divergente na discovery e `id_token` ausente na resposta de troca.
Os ramos de claims já nomeados em #973 não se repetem aqui.

## Comportamento preservado

Só logs novos (strings fixas e nomes de endpoint/algoritmo enum —
nenhum valor de claim, código ou segredo). Nenhuma regra de aceitação
ou status HTTP muda.
