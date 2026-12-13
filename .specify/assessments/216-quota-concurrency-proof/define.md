# Define — 216 quota concurrency proof

## Inputs used
intake.md · research.md (C: advisory-lock implementation `[EV]`, sequential-only proof `[EV]`, NC-1)

## Problem statement
The Seed checklist still lists concurrent aggregate quota as an open robustness residual, while the implementation already serializes quota checks with ordered advisory locks — but nothing proves the serialization under simultaneous uploads, so the checklist cannot be honestly closed and a real race (if the lock scope were wrong) would be invisible.

## Affected users & stakeholders
- Operators relying on per-org/workspace byte quotas as a multi-tenant guardrail.
- Developers touching upload/quota code later, who need a regression net for the lock ordering.

## Goals
- A DB contract drives N simultaneous uploads against a tiny quota and asserts the aggregate never exceeds it on disk or in metadata.
- The checklist record (OBJETIVO/ROADMAP item 5, quota part) is corrected to match the proven state.

## Non-Goals
- Changing quota values/defaults, storage layout, or upload API.
- Proving purge↔DB consistency, WS replay, or multi-node hub (separate residuals).
- Load/performance testing beyond the small deterministic concurrency probe.

## Success metrics
- New contract green repeatedly (3 consecutive runs) on disposable PG18; files leg floor rises 9→10 and the gate oracle passes at 169.
- If the contract fails, the lock fix lands in the same PR with the test as regression proof.

## Cost of inaction
The checklist stays pessimistic/stale and a future refactor could silently break lock ordering (org→workspace) with no failing test.

## Constraints
- Tests must be deterministic: quota 10 bytes, four simultaneous 6-byte uploads via the real HTTP router (tokio tasks), exactly one CREATED expected.
- No new dependencies; floors lockstep in `rust.yml` + `FLOORS` together.

## "Done" looks like
`db_quota_concurrent_uploads_serialize` (name in spec) passes 3× on a fresh PG, persisted active bytes ≤ quota, exactly one stored blob, zero `.tmp` orphans.
