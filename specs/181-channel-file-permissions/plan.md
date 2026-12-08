# Plan — 181

1. `flora-api/src/routes/channels.rs`: constantes de política + guard via
   `ensure_any_permission_in_tx` nos 4 handlers de mutação (create_channel
   após membership+workspace; post_message após canal/org e validação;
   edit/delete após autoria, com bypass admin no delete).
2. `flora-api/src/routes/files.rs`: upload multipart/metadata com guard
   `file:write` no caminho de escrita (após validate_tenant_scope);
   delete com regra dono-ou-`file:delete|admin`.
3. Contratos: `db_viewer_cannot_write_channels_or_messages` (messaging.rs)
   e `db_viewer_cannot_upload_or_admin_deletes_file` (files.rs) com
   atores Viewer/Member/Admin via papéis explícitos; fixtures existentes
   ganham permissões canônicas de produção onde atuam (o grep de callers
   define o conjunto).
4. Floors messaging 12, files 9 (total 134) em rust.yml/check_gate_integrity.py/AGENTS.md.
5. Roteiro + evidência; release documental 0.37.5.
