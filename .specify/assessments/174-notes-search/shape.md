# Shape - 174

1. Migração `20261207000004_notes_search.sql`: coluna gerada `search_tsv` (título + conteúdo, normalização `- . _`) e GIN parcial `WHERE is_deleted = false`.
2. `search.rs`: `include_notes`, bloco de query análogo ao de tasks, `result_type: "note"`; doc do filtro atualizada.
3. Frontend: `RESULT_LABELS.note` + chave i18n.
4. Contrato em `flora-tests/src/contract/search.rs`: nota buscável por termo do conteúdo, invisível para outra org e após delete; leg `search` 8 → 9 (129).
5. Lockstep em `rust.yml`, `check_gate_integrity.py`, `AGENTS.md`.

Blast radius: rota de busca e migração aditiva em notes. Rollback: reverter merge.
