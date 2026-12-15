# Bug — OIDC client_id numérico quebra a subida da API (2026-12-15)

## Sintoma (observado)

Deploy de staging do Coolify (2026-12-15T10:31–10:33Z, log colado pelo operador):
o container novo de `Flora - Staging (GHCR)` repetiu
`invalid type: found unsigned int, expected a string for key "OIDC.CLIENT_ID"`
e o Coolify fez **rollback** para o container anterior (staging permaneceu no ar).

## Causa

O Figment parseia valores de ambiente sem aspas como escalares TOML. Client IDs
do Zitadel são **só dígitos** (o depositado tem 18), então
`FLORA_OIDC__CLIENT_ID=<dígitos>` chega ao `OidcConfig` como inteiro, e o campo
`String` rejeita — a API nem sobe para responder `/health/ready`.

## Comportamento preservado (declarado antes do fix)

- Valores string existentes desserializam verbatim (comportamento atual).
- Semântica de campos ausentes inalterada (defaults via merge do Figment com
  `OidcConfig::default()`); valores compostos (objeto/lista) continuam erro.
- Nenhuma outra env ou campo muda; issuer/sescopos/redirects intocados.
