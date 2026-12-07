# Validate - 171

Veredito: approve (gates Rust/frontend verdes; e2e remoto pendente).

- FR-001 (export CSV escopado) -> T002/T005; contrato confere cabeçalho, quoting, ausência de outro workspace e `422` cross-org.
- FR-002 (import multipart + sumário) -> T003/T005; contrato confere `imported=2`, `skipped=2`, erros por linha e status persistido.
- FR-003 (validação por linha) -> T003; título vazio e status inválido são pulados sem abortar as válidas; limites de 255/5000.
- FR-004 (CSV RFC 4180 mínimo) -> T001; testes unitários de quoting, CRLF/BOM e aspas não fechadas.
- FR-005 (UI) -> T004; botões de exportar/importar no `/tasks`.
- SC-001 -> E1/E2/E3 PASS. SC-002 -> E4 PASS (11/11). SC-003 -> E6 PASS. SC-004 -> E5 PASS (126).
- Rollback: reverter o merge.
