# Plan — 191 must_change_password

## Arquivos

- `flora-core/src/migrations/sql/20261211000001_must_change_password.sql` — ADD COLUMN IF NOT EXISTS ... DEFAULT false.
- `flora-core/src/models/user.rs` — campo `must_change_password: bool` (serializado; default false em `new`).
- `flora-core/src/repositories/user_repository.rs` — coluna em todas as listas (9 SELECT/RETURNING + 2 INSERT com bind); novo `replace_password_hash` no trait + impl (UPDATE hash+updated_at+flag=false atomicamente).
- `flora-core/src/traits/repository.rs` — método no trait `UserRepository`.
- `flora-api/src/routes/rbac.rs` — `provision_new_member_user_in_tx` marca o flag.
- `flora-api/src/routes/auth.rs` — `password/login` inclui o flag; rota `POST /change-password` + handler (AuthExtractor, verify_or_dummy, validate_password, replace).
- `flora-tests/src/contract/auth.rs` — `db_password_change_clears_must_change_flag`; sementes existentes usam `User::new` (default false) sem mudança estrutural.
- Lockstep: piso `auth` 29→30 (`rust.yml`, `FLOORS`, AGENTS 159→160).

## Notas

- Literais `User { .. }` em testes/flora-core quebram em compile-time até ganhar o campo — corrigidos na mesma passada (default false, exceto onde o teste exercita o flag).
- Sessões pré-existentes seguem válidas após a troca na v1 (limitação registrada; revogação total é follow-up).
