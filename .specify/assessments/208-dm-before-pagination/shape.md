# Shape — 208 DM before pagination

Superfícies (sem migração, sem mudança de rota):

1. `flora-core` — `PgDmRepository::list_messages_before_in_tx(executor, org, conversation, before, limit)`: subquery `id < $before ORDER BY created_at DESC, id DESC LIMIT $n`, externa ASC (mesmo molde de `list_messages_in_tx`).
2. `flora-api` — query param `before` em `ListDmMessagesQuery`; parse UUID → 422 `field=before`; ambos cursores → 422; branch exclusivo no handler `list_messages`, dentro da mesma `TenantTx` e guard de participante.
3. `flora-tests` — contrato `db_dm_before_pagination_walks_backwards` (5 msgs, limit=2 andando para trás, vazio no início, 422 inválido/combinado, 403 não-participante); pisos `dms` 24→25 em `rust.yml` + `FLOORS`.
4. Frontend — `listDmMessages(id, after?, limit?, before?)`, helper puro `prependDmMessages` com dedup por id, botão load-older com restauração de scroll, chave pt-BR `dms.loadOlder`.
