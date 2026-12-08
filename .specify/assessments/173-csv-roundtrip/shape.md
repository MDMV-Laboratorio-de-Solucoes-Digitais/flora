# Shape - 173

1. `flora-core/src/utils/csv.rs`: `neutralize_formula(&str) -> String`, `restore_formula(&str) -> &str` (ou `String`), com testes unitários: prefixos neutralizados, round-trip, `'texto` preservado, string vazia.
2. `flora-api/src/routes/tasks.rs`: remove o `csv_safe` local; export usa `csv::neutralize_formula`; import aplica `csv::restore_formula` a título e descrição antes de validar.
3. `flora-tests/src/contract/tasks.rs`: a carga do import inclui `'=SUM(A1)`; contagem ajustada e assert de persistência `=SUM(A1)`.
4. Sem mudança de piso (nenhum teste ignorado novo).

Blast radius: util CSV e rotas de tasks. Rollback: reverter merge.
