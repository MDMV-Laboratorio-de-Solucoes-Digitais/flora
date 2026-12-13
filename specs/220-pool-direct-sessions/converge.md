# Converge 220 — remover superfície pool-direct morta de sessões (append-only)

- Implementação fiel ao spec sem desvios: −147/+11 em 4 arquivos; somente remoções + 1 asserção reescrita.
- Comportamento preservado declarado: logout, change-password (except_jti+CAS), revoke RBAC (_in_tx), create/find_by_jti — assinaturas e SQL intocados.
- A1 provada: leg DB auth 34/34 em PG18 descartável (tmpfs, 127.0.0.1:55432) incluindo o teste de rotação com a asserção por query direta.
- A2 provada: `cargo clippy --all-targets -D warnings` rc=0 e `cargo test --workspace` rc=0 — o compilador confirma o censo (nenhum chamador oculto).
- Sem migration, sem mudança de probe (11) ou pisos (170); `find_by_id` de outros repositórios (Workspace/Role/Task/Note/Notification) é escopo distinto e não foi tocado.
- Pendente: CI remoto no head exato + ACR (tríade).
