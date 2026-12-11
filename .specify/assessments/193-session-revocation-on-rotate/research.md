# Research — 193 revogação de sessões na troca de senha

Fontes primárias (código em dev@d464b18b2, 2026-12-11):

- Sessões: `PgSessionRepository` revoga via `UPDATE sessions SET is_active=false` (`revoke_by_jti`, `revoke_all_for_user`); o extractor recheca a sessão no banco a cada request — inativar basta, sem apagar linhas.
- Extractor expõe `claims.jti` — a sessão atual é identificável no handler sem novo lookup.
- `replace_password_hash` tem um único caller (`change_password`) — assinatura pode ganhar o predicado CAS (`password_hash = expected`) sem blast radius.
- Ordem segura: verificar atual → revogar as demais sessões → CAS replace. Se o CAS perde para uma rotação concorrente, as outras sessões já estão mortas e a atual (mantida) permite nova tentativa; se a revogação falha, nada foi rotacionado ainda.
- Refresh já distingue sessão inativa com 401 (contrato `db_refresh_rotates_jti_and_revokes_previous`) — prova HTTP pronta para o teste.
