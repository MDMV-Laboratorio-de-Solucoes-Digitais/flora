# Fix — fallback via userinfo para claims ausentes (2026-12-15)

## Mudança (um arquivo)

Arquivo: `flora-api/src/oidc.rs`

- `OidcDiscovery` ganha `userinfo_endpoint` (com validação de transporte
  na discovery, como os demais endpoints).
- Após verificar o ID token, se faltar `email_verified` ou `email`
  (`needs_userinfo_fill`), busca o userinfo com o access token recém-
  emitido (`fill_from_userinfo`, Bearer auth, falhas só logam).
- `apply_userinfo_claims` exige `sub` igual ao do ID token verificado e
  só preenche campos ausentes (`email`, `email_verified`, `name` e
  chaves extras não presentes). O veredito `email_verified` do userinfo
  só é adotado quando o e-mail dele coincide (normalizado) com o e-mail
  efetivo — nunca pareia endereço de uma fonte com veredito de outra.
  E-mail presente mas em branco conta como ausente para o fill.

## Fora de escopo

- Nenhuma regra de aceitação muda: os gates existentes decidem sobre o
  resultado mesclado. Provedores que já emitem tudo no ID token não
  disparam a chamada extra (`needs_userinfo_fill` falso).
