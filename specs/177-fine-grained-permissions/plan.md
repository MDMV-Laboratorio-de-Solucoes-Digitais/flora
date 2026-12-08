# Plan — 177

1. `flora-api/src/tenant.rs`: `ensure_any_permission_in_tx(state, conn, org_id, user_id, &[Permission])` — membership → role via repositórios `*_in_tx`, `Error::Forbidden("Insufficient permissions")` quando nenhuma casa ou papel ausente.
2. `flora-api/src/routes/tasks.rs`: aplicar em create/update/import (escrita) e delete.
3. `flora-api/src/routes/notes.rs`: aplicar em create/update (escrita) e delete.
4. Contratos: estender `flora-tests/src/contract/tasks.rs` e `notes.rs` com usuário Viewer (papel somente leitura criado no fixture) provando 403; subir floors em `rust.yml` + `check_gate_integrity.py`.
5. Roteiro + evidência em `.specify/validations/177-fine-grained-permissions/`; release note 0.37.3 (documental).
