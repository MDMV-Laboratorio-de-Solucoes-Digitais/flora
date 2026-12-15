# Diagnóstico — callback 503 sem linha de log identificadora (2026-12-15)

## Sintoma (observado)

Login SSO em staging após os fixes #970/#971/#972: authorize OK,
troca de código OK (latência ~1s no callback), resposta **503 sem
nenhum WARN** entre o início do callback e a resposta (log do container
20:00Z colado pelo operador). O frontend mapeia tudo para o mesmo
`exchange_failed`.

## Ramos silenciosos identificados no código

Em `flora-api/src/oidc.rs`, quatro rejeições retornam
`Error::OidcProvider` sem log:

1. `nonce` divergente da transação (`verify_id_token_inner`);
2. `sub` vazio;
3. `email_verified != Some(true)` na extração da identidade;
4. claim `email` ausente.

As demais falhas do caminho já emitem WARN (header/JWK/troca/JSON).

## Comportamento preservado

Nenhuma decisão muda: mesmos retornos, mesmos status HTTP. Os novos
logs carregam só presença/booleano (`email_verified` como `Option<bool>`,
presente/ausente) — nunca valores de claim, código ou segredo.
