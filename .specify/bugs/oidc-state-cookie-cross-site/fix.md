# Fix — SameSite condicional no cookie de state OIDC (2026-12-15)

## Mudança (um arquivo)

Arquivo: `flora-api/src/routes/auth.rs`

- Novo helper `const fn state_cookie_same_site(secure)`: `"None"` quando
  `secure`, `"Lax"` caso contrário (`SameSite=None` exige `Secure`).
- `state_cookie` e `cleared_state_cookie` passam a usar o helper; o resto
  da serialização do cookie é idêntico.

## Fora de escopo

- Método de autenticação do cliente no token endpoint (hipótese sequencial
  a testar só depois que o cookie atravessar: app Zitadel em `Basic` vs.
  Flora em `client_secret_post`).
- Contrato do teste existente (`flora-tests/src/contract/auth.rs`) não
  muda: com `base_url` HTTP default ele continua esperando `Lax`.
