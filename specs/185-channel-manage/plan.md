# Plan — 185

1. `flora-core/src/repositories/channel_repository.rs`: `update_name_in_tx(executor, org_id, id, name)` e `delete_in_tx(executor, org_id, id) -> bool` (rows_affected), org-scoped.
2. `flora-api/src/routes/channels.rs`: rotas PATCH/DELETE `/{channel_id}`; listas CHANNEL_WRITE (rename) e CHANNEL_DELETE; lookup org via find_by_id_in_tx + checagem organization_id (padrão list_messages: cross-org → ChannelNotAccessible).
3. `flora-tests/src/contract/messaging.rs`: novo contrato `db_channel_rename_and_delete_permissions` (Member rename ok/delete 403, Viewer 403 ambos, admin delete 204+cascade, cross-org negado); floor messaging 13/total 138.
4. Frontend `channels/+page.svelte` + `api/channels.ts`: rename inline + delete com confirmação, gated; refresh da lista pós-mutação.
5. Gates; PR->dev; ACR; merge; promoção 0.37.8 escalada.
