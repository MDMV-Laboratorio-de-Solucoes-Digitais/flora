# Plan 208 — DM before pagination

Base `github/dev@3609a901a4`. Sem migração.

1. `flora-core/src/repositories/dm_repository.rs`: novo `list_messages_before_in_tx` (subquery DESC+LIMIT sobre `id < $before`, externa ASC), clamp 1..100, mesmo molde de `list_messages_in_tx`.
2. `flora-api/src/routes/dms.rs`: campo `before` em `ListDmMessagesQuery`; parse/validação e exclusividade com `after` antes da `TenantTx`; branch no handler existente.
3. `flora-tests/src/contract/dms.rs`: `db_dm_before_pagination_walks_backwards`; pisos `dms` 24→25 (`rust.yml`, `check_gate_integrity.py`).
4. Frontend: `listDmMessages(id, after?, limit?, before?)`; `prependDmMessages` puro em `lib/utils/dmMessages.ts` (+ unit); página `dms/+page.svelte` com estado `hasOlderMessages`/`isLoadingOlder`, captura/restauração de scroll via `tick()`; chave `dms.loadOlder` em `pt-BR.ts`.
5. Verificação: contrato DB em PG18 descartável (leg `dms`), fmt/clippy/workspace, frontend check/lint/unit/build, gate oracle; capturas antes/depois headless da página de DMs.
