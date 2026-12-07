# Analyze - 169

- **FR-001** (autor anexa) → T004 (guard de autor) e T006 (contrato).
- **FR-002** (multipart, MIME, limite) → T003/T004/T005 e T006.
- **FR-003** (metadados na listagem) → T001/T002/T004.
- **FR-004** (download só participantes) → T004 e T006.
- **FR-005** (limpeza no delete) → T003/T004 e T006.
- **FR-006** (substituição) → T002/T003/T004.
- **SC-001..004** → T007/T008.
- **Consistência**: o contrato JSON de `POST /messages` não muda; a migração é aditiva; nenhum gate é enfraquecido (só o piso aumenta). 0 contradições, 0 clarificações.
