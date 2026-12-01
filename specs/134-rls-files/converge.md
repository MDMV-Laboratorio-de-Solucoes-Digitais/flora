# Convergence — 134: files na transação tenant

> Append-only. Each entry records a convergence pass; historical entries are not rewritten.

## 2026-12-01 — post-implementation pass

**Intent inventory** (from `spec.md`):
- FR-001..FR-003: tenant transaction, membership guard, workspace guard.
- FR-004: get/list/create-with-quota/soft-delete on the tenant executor.
- FR-005: upload staging outside the transaction.
- FR-006: `reassert()` before commit and rollback on error.
- FR-007..FR-008: DTO/status/limits preserved; fail-closed cross-org.
- FR-009..FR-010: repository/service `*_in_tx` methods.
- FR-011..FR-014: 8 file contracts, gate 11/92, proof, no policy/migration/frontend changes.

**Codebase classification**:
- Implemented: `FileRepository` methods; `FileService` staging/persist and `*_in_tx` variants; six routes on `TenantTx`; GUC proof helper.
- Preserved: public DTOs, routes, statuses, limits, quota, storage path, SHA-256, download headers.
- Deferred by design: policies/FORCE/roles/connection string; S3/RustFS; purge/cleanup beyond best-effort.

**Findings**:
- No CRITICAL/HIGH/MEDIUM gap against the spec.
- INFO: upload performs a short preflight tenant transaction and a second short write transaction; bytes are not written under either transaction.
- INFO: the RLS runtime remains inert; the proof is disposable and does not alter the target DB.

**Action**: no new convergence tasks. The increment is ready for `validate`/`release`.
