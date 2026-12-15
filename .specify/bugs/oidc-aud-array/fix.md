# Fix — claim `aud` string-ou-lista (2026-12-15)

## Mudança

- `flora-api/src/oidc.rs`: `aud: Vec<String>` com helper
  `de_audience` (string vira lista unitária; lista de strings passa;
  qualquer outro tipo é erro). Retorno qualificado como
  `std::result::Result` porque o alias `Result` do arquivo é o de
  `flora_core::Error`.
- Literais atualizados: `claims_with_extra` (testes do módulo) e
  `flora-tests/src/holdout/oidc.rs` (`vec![AUDIENCE]`).

## Fora de escopo

- Nenhuma mudança na validação de audiência (continua no `jsonwebtoken`).
- `MockIdTokenClaims` do mock de testes emite string e segue válido.
