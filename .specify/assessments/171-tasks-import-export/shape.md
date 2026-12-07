# Shape - 171

1. `flora-core/src/utils/csv.rs`: `escape_field`, `write_row`, `parse` (RFC 4180) + testes unitários; exportado em `utils/mod.rs`.
2. `flora-api/src/routes/tasks.rs`: `GET /export` (guards iguais ao list; `find_by_workspace_id_in_tx`; filtro org/não deletado; resposta `text/csv`) e `POST /import` (multipart; guards; parse; `create_in_tx` por linha; sumário JSON).
3. Frontend `/tasks`: botão de exportar via `ApiClient.downloadBlob`, input de arquivo + `FormData` para importar e recarregar a lista.
4. `flora-tests/src/contract/tasks.rs`: 2 contratos (export escopado; import cria válidas e reporta inválidas) → piso `tasks` 9 → 11 (126).
5. `rust.yml`, `check_gate_integrity.py`, `AGENTS.md` em lockstep.

Blast radius: rotas de tasks, util CSV e UI de tasks. Rollback: reverter merge.
