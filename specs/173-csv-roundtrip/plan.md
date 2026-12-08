# Plan - 173

1. `csv.rs`: `neutralize_formula`, `restore_formula`, testes unitários.
2. `tasks.rs`: usar o par no export/import (título e descrição), removendo o helper local.
3. Contrato de import: linha `'=SUM(A1)` e assert `=SUM(A1)` persistido; contagem ajustada.
4. Gates: fmt/clippy/workspace; tasks em PG18; gate; frontend não é tocado (mas manter check se barato).

## Riscos

- A restauração heurística altera um título legítimo `'=x`; documentado no release e no PR.
