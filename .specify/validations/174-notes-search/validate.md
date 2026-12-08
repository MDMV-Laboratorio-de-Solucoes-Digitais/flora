# Validate - 174

Veredito: approve (gates Rust/frontend verdes; e2e remoto pendente).

- FR-001 (notas na busca) -> T001/T002/T004; contrato encontra a nota e confere o snippet/type.
- FR-002 (filtro `type=note`) -> T002; contrato usa `type=note`.
- FR-003 (isolamento/exclusão) -> T001/T004; contrato confere nota apagada ausente e outra org sem vazamento.
- FR-004 (label) -> T003; `RESULT_LABELS.note` e chave pt-BR.
- SC-001 -> E1/E2/E3 PASS. SC-002 -> E4 PASS (9/9). SC-003 -> E5 PASS (129). SC-004 -> E6 PASS.
- Rollback: reverter o merge; a coluna gerada pode permanecer sem uso.
