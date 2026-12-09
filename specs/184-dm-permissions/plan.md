# Plan — 184

1. `flora-api/src/routes/dms.rs`: constantes de política (espelho de channels.rs/files.rs) + `ensure_any_permission_in_tx` nos 4 handlers de mutação, antes de qualquer escrita/anexo.
2. `flora-tests/src/contract/dms.rs`: fixture Member ganha permissões canônicas de produção (message:write/edit, file:write); novo contrato `db_viewer_participant_cannot_write_dms` (Viewer 403 em post/edit/delete/attach, leituras 200; Member post/edit ok, delete próprio 403 sem message:delete; Admin ok). Floor dms 24/total 137.
3. Frontend `dms/+page.svelte`: gates via PermissionStore (composer disabled sem post list; attach oculto sem file:write; edit/delete só com listas).
4. Gates locais; PR->dev; ACR; merge; promoção 0.37.7 escalada.
