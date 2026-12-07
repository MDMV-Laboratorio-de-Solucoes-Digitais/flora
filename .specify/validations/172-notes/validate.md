# Validate - 172

Veredito: approve (gates Rust/frontend verdes; e2e remoto pendente).

- FR-001 (CRUD por membro, org da sessão, workspace validado) -> T001/T002/T005; contrato cobre create/list/get/patch/delete e o `422` cross-org.
- FR-002 (listar/ler sem cruzar orgs) -> T002/T005; contrato de isolamento: get/patch/delete `404` para outra org.
- FR-003 (título 1–255, conteúdo ≤ 50.000) -> T001/T002; CHECK no banco + `validator` na rota; contrato testa título vazio.
- FR-004 (exclusão suave) -> T001/T005; após delete, GET `404` e lista vazia.
- FR-005 (UI) -> T004; página `/notes` com lista, editor, preview escapado e exclusão; link na sidebar.
- SC-001 -> E1/E2/E3 PASS. SC-002 -> E4 PASS. SC-003 -> E6 PASS (markdown escape incluso). SC-004 -> E5 PASS (13 legs/128).
- Rollback: reverter o merge.
