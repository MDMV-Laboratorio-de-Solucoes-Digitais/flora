# Shape — 191 must_change_password

1. **Migration forward-only** `20261211000001`: `ALTER TABLE users ADD COLUMN IF NOT EXISTS must_change_password BOOLEAN NOT NULL DEFAULT false`.
2. **Modelo/repo**: campo no `User` (default false no construtor); coluna em todas as listas SELECT/RETURNING do `PgUserRepository` + binds dos INSERTs; novo método de trait `replace_password_hash(id, hash, updated_at)` que grava hash + `password_updated_at` e limpa o flag atomicamente.
3. **Provisionamento**: `provision_new_member_user_in_tx` marca `must_change_password=true` no usuário criado (único caminho admin-provisioned com senha conhecida).
4. **Login**: resposta de `password/login` ganha `must_change_password` (bool da linha do usuário).
5. **Troca**: `POST /auth/change-password` com `AuthExtractor` (sessão verificada), body `{current_password, new_password}` → valida nova (policy existente), verifica atual contra o hash (dummy-safe), substitui hash e limpa flag; erros: sem senha local/credencial errada → 401 `InvalidCredentials`; nova inválida → 422 `Validation`.
6. **Contrato**: novo teste DB no leg `auth` (flag no login → troca errada → troca fraca → troca ok → flag limpo no relogin); piso auth 29→30 lockstep.
