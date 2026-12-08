# Plan - 174

1. Migração `20261207000004_notes_search.sql` (coluna gerada + GIN parcial).
2. `search.rs`: `include_notes`, bloco SQL, mapeamento `"note"`, doc do filtro.
3. Frontend: `RESULT_LABELS.note` e `search.type.note`.
4. Contrato em `contract/search.rs` + piso `search` 9 (129) em `rust.yml`, gate e AGENTS.

## Riscos

- Piso novo exige lockstep; o teste reutiliza seeds existentes.
- A coluna gerada é recalculada pelo banco; sem backfill manual.
