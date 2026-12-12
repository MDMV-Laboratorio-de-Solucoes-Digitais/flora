# Shape — 193 revogação de sessões na troca de senha

1. **Trait sessões:** novo `revoke_all_for_user_except_jti(user_id, except_jti) -> Result<u64>` — `UPDATE sessions SET is_active=false WHERE user_id=$1 AND jti<>$2 AND is_active=true`, retorna contagem afetada.
2. **Trait usuários:** `replace_password_hash(id, expected_current_hash, new_hash, updated_at)` vira CAS — `... AND password_hash=$4`; sem linha ⇒ `false` (handler já mapeia para 401).
3. **Handler:** após provar a senha atual (verify_or_dummy, inalterado): revoga as demais sessões (`auth.claims.jti`) propagando erro; depois CAS replace; resposta inalterada.
4. **Contrato:** novo `db_password_change_revokes_other_sessions` no leg `auth` — dois logins, troca pela sessão B, A recebe 401 no refresh, B refresha 200 voltando 1 sessão ativa; asserts CAS diretos no repositório (hash velho recusado sem gravar, hash certo grava e limpa flag). Piso auth 30→31 lockstep.
