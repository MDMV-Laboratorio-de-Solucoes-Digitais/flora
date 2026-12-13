# Shape — 216 quota concurrency proof

## Option 1 — Do nothing (keep the sequential test only)
Appetite: small (zero). The lock code stays unproven under concurrency; checklist item stays open forever or gets closed on faith. Rejected: the whole point is the missing proof.

## Option 2 — Concurrent contract at HTTP level (recommended)
Add one DB contract beside the sequential quota test: same fixture (10-byte org+workspace quota), four simultaneous 6-byte multipart uploads through the real router via spawned tasks, asserting exactly one `201`, three `413 file_too_large`, one persisted row/blob, zero `.tmp` orphans, run three times in the test.
- **Appetite:** small (budget: 1 test + floor bumps + checklist correction lines).
- **Trade-offs:** exercises the true production path (staging outside tx, quota inside `TenantTx`); deterministic because the advisory lock serializes SUM+INSERT regardless of scheduling.
- **Rabbit holes:** HTTP harness flakiness (port/blob cleanup) — mitigated by mirroring the sequential test's temp-storage config.
- **What kills it:** if the contract fails, Option 2 becomes fix+proof (still same shape).

## Option 3 — Repository-level lock unit test only
Drive `create_with_quota` concurrently at the repository layer, skipping HTTP/blob staging.
- **Appetite:** small. **Trade-offs:** faster and narrower, but misses the handler's staging-outside-tx interaction (orphan blobs on rejection) — the sequential test already covers part of that; the concurrent claim is about the whole path. Rejected as the primary shape.

**Recommended option:** Option 2 — Concurrent contract at HTTP level.

## Fora do shape (out of scope of the recommended option)
Quota defaults/values; purge↔DB consistency; WS replay; multi-node hub; performance/load characterization.

## Assumptions to Validate
- A1: `pg_advisory_xact_lock(hashtext(key))` taken in org→workspace order inside the quota tx serializes SUM+INSERT across concurrent connections on PG18 (specify executes it).
- A2: Rejected concurrent uploads clean their staged `.tmp` blobs under contention (asserted in the contract).
