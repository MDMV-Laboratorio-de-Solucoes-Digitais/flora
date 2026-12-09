# Decision — 187 channel soft-delete + restore

Veredito: go

Context: cycle 185 shipped hard delete of channels (FK cascade destroys
messages). Tasks/files/messages already soft-delete via `is_deleted`.
A misclicked channel delete is unrecoverable today. This cycle converts
channel deletion to soft-delete and adds restore.

Decision:

- Migration: `is_deleted BOOLEAN NOT NULL DEFAULT FALSE` +
  `deleted_at TIMESTAMPTZ` on `channels`, partial index mirroring the
  existing `idx_*_is_deleted` pattern.
- Model/repo: `Channel` gains `is_deleted`/`deleted_at`; every read
  filters `NOT is_deleted` — find_by_id(_in_tx) returns None for deleted
  (so routes answer the existing 404/ChannelNotAccessible paths),
  list-by-workspace excludes them, WS persist resolves through
  find_by_id_in_tx (deleted channel -> Forbidden outcome, unchanged).
- DELETE handler: sets is_deleted/deleted_at inside the tenant tx
  (permission guard unchanged); messages are preserved. Idempotent:
  deleting an already-deleted channel is 404 (lookup excludes deleted).
- Restore: `POST /channels/{id}/restore` with
  `channel:write|workspace:admin|org:admin` — clears the flag; 404 when
  the channel is not deleted (or missing/cross-org). Restore is a write
  (not delete-permission): whoever could create/rename can undo a delete;
  audit via the response + logs.
- Frontend: deleted channels disappear from lists exactly as today
  (server filters); no restore UI this cycle (API-only restore, named
  follow-up) — the win is data preservation + API recoverability.

DoD: delete -> channel invisible everywhere (list/read/post/WS), data
(rows) preserved with deleted_at set; restore -> visible again with
messages intact; permission matrix unchanged; messaging contract proves
soft semantics (row survives, reads 404, restore round-trip); floor
messaging 13 stays (assertions inside the existing deletion contract
extended, no new test) or +1 -> 14 if a separate restore case is cleaner.
