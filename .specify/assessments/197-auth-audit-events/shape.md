# Shape — 197 eventos de auditoria de autenticação

1. **`password_login`:** substituir o `if !password_ok || inactive` por motivo computado (`unknown_user` > `inactive_user` > `no_password_hash`/`wrong_password`) com `tracing::info!` antes do mesmo 401; falha do consumo wildcard loga `wildcard_consumed`; sucesso loga `user_id` + `must_change_password` antes do `Ok`.
2. **`change_password`:** renomear `_revoked_count` → `revoked_count`; capturar `was_forced` do usuário lido; após o CAS, `tracing::info!` com os três campos; resposta vira `{must_change_password:false, revoked_sessions:<n>}` (aditivo).
3. **Contrato:** estender `db_password_change_revokes_other_sessions` para asseverar `revoked_sessions == 1` no corpo 200 (sem teste novo; piso 31 intacto).
4. **Frontend:** nenhum arquivo muda (campo extra ignorado); aviso na UI fica como follow-up registrado.
