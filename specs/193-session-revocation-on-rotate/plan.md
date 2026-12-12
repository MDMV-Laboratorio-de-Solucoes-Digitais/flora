# Plan — 193 revogação de sessões na troca de senha

## Arquivos

- `flora-core/src/traits/repository.rs` — `revoke_all_for_user_except_jti` no trait `SessionRepository`; assinatura CAS de `replace_password_hash` no trait `UserRepository`.
- `flora-core/src/repositories/session_repository.rs` — impl do UPDATE com contagem.
- `flora-core/src/repositories/user_repository.rs` — predicado `AND password_hash = $4` no UPDATE.
- `flora-api/src/routes/auth.rs` — ordem verify → revoke-except (`auth.claims.jti`) → CAS; docstring atualizada (sai o "follow-up", entra a garantia).
- `flora-tests/src/contract/auth.rs` — contrato novo (HTTP + asserts de repositório).
- Lockstep: piso `auth` 30→31 (`rust.yml`, `FLOORS`, AGENTS 160→161).

## Notas

- Único impl de `SessionRepository` é `PgSessionRepository` e único caller de `replace_password_hash` é o handler — mudanças de trait sem mocks quebrados (verificado por grep).
- WebSocket: hub revalida a sessão no banco periodicamente; sessão inativada cai na próxima revalidação (comportamento existente, sem código novo).
