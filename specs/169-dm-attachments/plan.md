# Plan - 169

## Backend

1. `flora-core/src/migrations/sql/20261207000001_dm_attachments.sql`: 5 colunas + CHECK all-or-nothing.
2. `flora-core/src/models/dm.rs`: campos `Option` em `DmMessage`.
3. `flora-core/src/repositories/dm_repository.rs`: colunas em todos os SELECT/RETURNING + `set_attachment_in_tx`.
4. `flora-core/src/services/file_service.rs`: `StoredDmAttachment`, `store_dm_attachment` (streaming + sniff), `read_dm_attachment`, `discard_dm_attachment`.
5. `flora-api/src/routes/dms.rs`: DTO `attachment`, upload multipart, download, limpeza no delete; rotas novas.

## Frontend

6. `apps/frontend/src/lib/api/dms.ts`: tipo do anexo, `uploadDmAttachment`, `downloadDmAttachment` (blob).
7. `apps/frontend/src/routes/(app)/dms/+page.svelte`: seletor no composer, upload após criar a mensagem, link de download na bolha.
8. `apps/frontend/src/lib/i18n/pt-BR.ts`: chaves.

## Testes

9. `flora-tests/src/contract/dms.rs`: round-trip de anexo, autorização de download, limpeza no delete; piso `dms` atualizado em `rust.yml`, `check_gate_integrity.py` e `AGENTS.md`.
10. Gates: `cargo fmt/clippy/test`, frontend `check/lint/unit`, e2e `/dms`.

## Riscos

- Migração: aditiva, sem backfill.
- Storage órfão em falha de DB: o path é descartado no erro (padrão do files).
- Quota de DM não se aplica a arquivos de workspace; documentado.
