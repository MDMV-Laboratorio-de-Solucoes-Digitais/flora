# Shape - 169

## Forma

1. **Migração aditiva** `20261207000001_dm_attachments.sql`: `attachment_name`, `attachment_mime`, `attachment_size_bytes`, `attachment_checksum`, `attachment_path` em `dm_messages`, com CHECK all-or-nothing (o limite real vem de `FLORA_STORAGE__MAX_UPLOAD_BYTES`).
2. **Modelo** `DmMessage`: 5 campos `Option`, preenchidos como `None` no construtor.
3. **Repositório**: colunas incluídas em todos os SELECT/RETURNING; novo `set_attachment_in_tx` (UPDATE ... RETURNING).
4. **FileService**: `DmAttachment` + `store_dm_attachment` (streaming, path `orgs/{org}/dms/{conversation}/{message}/{uuid}`), `read_dm_attachment`, `discard_dm_attachment`; helper privado de sniff compartilhado com `stage_upload`.
5. **Rotas**: `POST /{conversation_id}/messages/{message_id}/attachment` (multipart) e `GET .../attachment` (download). DTO ganha `attachment` opcional. Delete limpa o storage após o commit.
6. **Frontend**: input de arquivo no composer, upload após enviar, exibição e download autenticado via `downloadBlob`.
7. **Testes**: contratos DB em `flora-tests/src/contract/dms.rs`; piso `dms` sobe (workflow + gate script + AGENTS).

## Blast radius

API de DMs, migração aditiva, UI de DMs. Rollback: reverter o merge (a migração é append-only e pode ficar aplicada sem uso).
