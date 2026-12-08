# Intake - 173

- **Bug**: o export de tarefas neutraliza prefixos de fórmula (`'=`, `'+`, `'-`, `'@`) para evitar CSV injection; o import grava o valor literal com o `'`. Um backup exportado e reimportado corrompe títulos/descrições que começam com `= + - @` (ACR do #643, L2).
- **Consumidor**: usuários que usam export/import como backup ou migração.
- **Evidência [EV]**: `flora-api/src/routes/tasks.rs` (`csv_safe` no export; import grava `title` sem reverter) e contrato de export que exige `'=SUM(A1)`.
- **Escopo**: par neutralizar/restaurar em `flora-core/src/utils/csv.rs`, usado pelo export e pelo import de tarefas, com testes unitários e de contrato.
- **Fora de escopo**: outros formatos, outras entidades, preservar um título legítimo que comece com `'` seguido de caractere de fórmula (limitação documentada).
