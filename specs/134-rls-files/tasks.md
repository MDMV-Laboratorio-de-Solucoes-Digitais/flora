# Tasks — 134: files na transação tenant

**Input**: `specs/134-rls-files/{spec,plan,checklist}.md`

## Phase 1 — Repository

- [x] T001 Add `find_by_id_in_tx`, `find_by_workspace_id_in_tx`, `create_with_quota_in_tx` and `soft_delete_in_tx` to `FileRepository` in `flora-core/src/traits/repository.rs`.
- [x] T002 Implement the four methods in `flora-core/src/repositories/file_repository.rs`, preserving SQL, bindings, quota advisory locks and errors; refactor `create_with_quota` to share the quota helper without double transaction.
- [x] T003 Add `file_repository` unit/contract coverage only if needed; do not add a new `db_` function (floor `files=8`).

## Phase 2 — Service

- [x] T004 Add `StagedUpload` and `stage_upload` in `flora-core/src/services/file_service.rs`, moving storage/sniff logic out of `upload_file` without changing limits, MIME, checksum or logs.
- [x] T005 Add `persist_staged_upload_in_tx`, `upload_file_in_tx`, `create_file_in_tx`, `get_file_in_tx`, `list_files_in_tx` and `delete_file_in_tx`; keep existing methods working for other callers.
- [x] T006 Ensure cleanup best-effort on staging/persist errors and preserve the original error.

## Phase 3 — Routes

- [x] T007 Add `begin_tenant`/`TenantTx`, `finish_tenant_tx`, `require_org_uuid` and `ensure_member_in_tx` to `flora-api/src/routes/files.rs`.
- [x] T008 Migrate `get_file`, `download_file`, `delete_file`, `list_files` and `upload_file_metadata` to the tenant transaction and `*_in_tx` service methods.
- [x] T009 Migrate `upload_file_multipart`: stage bytes outside the tx, clean up on validation/persist error, then persist metadata/quota in a short `TenantTx`.
- [x] T010 Preserve DTOs, status codes, headers, route paths, limits, quota semantics and error messages.

## Phase 4 — Tests / Evidence

- [x] T011 Extend an existing `contract::files::db_` test with a `begin_tenant` GUC/reassert/no-leak proof; keep exactly 8 `db_` functions.
- [x] T012 Run fmt, clippy, deny, `cargo test --workspace`, the 8 file contracts, `check_gate_integrity.py` and the disposable policy proof; write `evidence.md`.
- [x] T013 Write `validate.md` (R4) and `release.md` (R7); append the cycle note to `.specify/memory/STATE.md`.

## Dependencies

- T001→T002→T004→T005→T007→T008/T009→T011→T012→T013.
- T003 is conditional and must not change the floor.
