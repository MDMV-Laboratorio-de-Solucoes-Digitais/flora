# Shape - 172

1. Migração `20261207000003_notes.sql`: tabela `notes` com FKs, CHECKs de tamanho, índice parcial por workspace, RLS habilitada.
2. `flora-core/src/models/note.rs`: `Note`, `CreateNoteInput`, `UpdateNoteInput`.
3. `flora-core/src/repositories/note_repository.rs`: `PgNoteRepository` com `create_in_tx`, `find_by_id_in_tx`, `list_by_workspace_in_tx`, `update_in_tx`, `soft_delete_in_tx`.
4. `flora-api/src/routes/notes.rs`: `GET/POST /`, `GET/PATCH/DELETE /{id}`, guards de membro/workspace, DTO.
5. Frontend: `lib/api/notes.ts`, `lib/utils/markdown.ts` (+ teste), rota `(app)/notes/+page.svelte`, link na sidebar, i18n.
6. Testes: leg nova `notes` (2 contratos) → `rust.yml`, FLOORS, AGENTS.

Blast radius: módulo novo, sem alterar os existentes. Rollback: reverter merge.
