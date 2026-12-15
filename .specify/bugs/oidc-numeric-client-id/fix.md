# Fix — desserialização tolerante para credenciais OIDC (2026-12-15)

## Mudança (um arquivo)

Arquivo: `flora-core/src/config/oidc.rs`

- Novo helper privado `de_string`: desserializa qualquer escalar
  (string/número/bool) para `String` via `serde_json::Value`; compostos
  retornam erro de desserialização.
- Aplicado com `#[serde(deserialize_with = "de_string")]` em
  `OidcConfig::client_id` e `::client_secret` (o secret pode, em tese,
  também ser só dígitos).

## Fora de escopo

- Nenhuma mudança de precedência do Figment nem dos demais campos/envs.
- O contorno operacional imediato (aspas no valor da env no painel) segue
  válido como ponte, mas o fix remove a dependência dele em qualquer
  ambiente que receba envs sem aspas.
