# Plan - 171

## Backend

1. `flora-core/src/utils/csv.rs`: `escape_field`, `write_row`, `parse` (aspas, `""`, CRLF/LF, BOM) + testes unitários; `utils/mod.rs` exporta.
2. `flora-api/src/routes/tasks.rs`:
   - `export_tasks`: guards de membro/workspace, `PgTaskRepository::find_by_workspace_id_in_tx`, filtro org/não deletado, CSV com `id,title,description,status,assignee_id,created_at,updated_at`, `Content-Disposition`.
   - `import_tasks`: multipart (`workspace_id`, `file`), guards, parse do CSV, cabeçalho por nome (`title` obrigatório; `description`, `status` opcionais), criação via `create_in_tx`, sumário `{imported, skipped, errors}`.
   - rotas `/export` e `/import` antes de `/{id}`.

## Frontend

3. `/tasks`: botão Exportar (`downloadBlob`) e input de arquivo (FormData → import → recarregar).

## Testes

4. `flora-tests/src/contract/tasks.rs`: export escopado (org/workspace) e import com válidas/inválidas.
5. Piso `tasks` 9 → 11 (126) em `rust.yml`, `check_gate_integrity.py` e `AGENTS.md`.
6. Gates: fmt/clippy/workspace; tasks em PG18; gate; frontend check/lint/unit.

## Riscos

- Parser CSV: coberto por testes unitários de casos citados.
- Import parcial: cada linha é independente; a transação mantém as válidas mesmo se uma linha falhar (contagem, não rollback total).
