# Research — 216 quota concurrency proof

**Evidence confidence (overall): high**

Decisional question: is there a real quota race to fix, or only a missing proof? Criterion: a concurrent-upload contract either passes deterministically (close as proven) or fails (fix the lock scope).

## Layer (single sequential axis, orchestrator-executed)

- `codigo-e-teste-existente` (pergunta: a serialização declarada no código se sustenta sob uploads simultâneos?) — findings below, all `[EV]` by inspection on head `561cebcadc`.

## Findings `[EV]`

- `create_with_quota_on` (`flora-core/src/repositories/file_repository.rs:58-143`) takes `pg_advisory_xact_lock` on org then workspace keys (ordered), then SUMs active bytes and inserts — all in the caller's transaction (`create_with_quota` begins one; `create_with_quota_in_tx` joins the handler's `TenantTx`). Concurrent writers therefore serialize before the SUM.
- Existing contract `db_aggregate_quota_rejects_second_upload` (`flora-tests/src/contract/files.rs:975`) proves the sequential boundary (10-byte quota, first 6B accepted, second 413) and blob/temp hygiene — but issues uploads one at a time.
- No concurrent-upload test exists (grep `concurrent` in `flora-tests` finds none for quota).
- Blob staging happens outside the quota transaction (handler stages, then metadata+quota in tx — cycle 134 design); rejected uploads must not leave `.tmp` orphans (asserted sequentially today).

## Evidence Against the Idea

- If the advisory locks work as written, the new contract passes trivially and the only change is the test + floors — a small, honest increment, but it must be labeled proof, not a behavior fix.
- `hashtext` collisions could in principle serialize unrelated orgs (false sharing) or — if two distinct keys collide into the same lock — never under-serialize: collisions only add contention, never remove exclusivity for the same key text. The race this test hunts (same org, same workspace) uses identical key strings, so collisions cannot mask a failure here.

## Gaps & Open Questions

- NC-1 (does serialization hold under simultaneous HTTP uploads?) — answered by executing the contract (specify T001); if it fails, the fix is in-scope (lock scope/order), making this a fix cycle, not just proof.

## Sources
- `flora-core/src/repositories/file_repository.rs:58-143,265-290`; `flora-tests/src/contract/files.rs:973-1070`; `flora-core/src/services/file_service.rs:159-210` (quota entry points).

Provisional disposition: ADOPT proof-first (see decision.md matrix).
