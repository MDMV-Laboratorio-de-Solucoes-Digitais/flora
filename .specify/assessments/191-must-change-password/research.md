# Research — 191 must_change_password

Fontes primárias (código em dev@065b53f20, 2026-12-11):

- Provisionamento: `provision_new_member_user_in_tx` (rbac.rs) cria `User::new` + hash precomputado dentro da TenantTx; `User::new` não tem o campo.
- Login local: `password_login` (auth.rs) devolve `{session_token, expires_in, user_id, next_step}` — claims não carregam flag; o lugar natural é o payload JSON da resposta.
- Senha: `PasswordService::validate_password` (15..1024 + complexidade → `Error::Validation` 422), `hash`, `verify_or_dummy` (anti-enumeração).
- Repositório de usuários: 9 listas de colunas explícitas + 2 INSERT/RETURNING em `user_repository.rs` — todas precisam da coluna nova; inserts precisam do bind.
- Refresh já recheca membership (ciclo 202) mas não o flag: trocar a senha invalida sessions antigas? Decisão na shape: troca limpa flag e mantém a sessão atual válida (o ator acabou de provar posse da credencial antiga); sessões antigas seguem válidas até refresh/expiração — registrado como limitação v1, revogação total é follow-up.
