# Validate - 169

Veredito: approve (gates Rust/frontend verdes; e2e remoto pendente).

- FR-001 (só o autor anexa) -> T004; contrato `db_dm_attachment_upload_list_download_and_authorization` prova `403` para o par e para não participante.
- FR-002 (multipart, nome/MIME/limite) -> T003/T004; `store_dm_attachment` reutiliza sanitização, allowlist, sniff e `max_upload_bytes`.
- FR-003 (metadados na listagem) -> T001/T002; o contrato confere `attachment_name` na listagem do par.
- FR-004 (download só participantes) -> T004; o contrato confere bytes, `Content-Type` e `403` para não participante.
- FR-005 (limpeza no delete) -> T004; contrato `db_dm_attachment_replace_and_delete_cleanup` prova que os bytes somem após delete.
- FR-006 (substituição) -> T002/T003/T004; mesmo contrato prova path novo e remoção do antigo.
- SC-001 -> E1/E2/E3 PASS. SC-002 -> E4 PASS (22/22). SC-003 -> E6 PASS; e2e remoto em E7. SC-004 -> E5 PASS.
- Rollback: reverter o merge; migração aditiva pode permanecer sem uso.
