# Release record — 216 concurrent quota proof

## Changelog
- New DB contract proving aggregate byte quota holds under simultaneous uploads (ordered advisory locks serialize quota check + insert; exactly one of four concurrent 6-byte uploads fits a 10-byte quota).
- Gate floors: `files` leg 9→10 (oracle total 168→169). No runtime behavior, API, quota default, or storage-layout change.

## SemVer
Test-only change → **PATCH** proposed at tag time (no user-visible behavior change). No version bump in this PR (tag act remains the SWE's).

## Rollback
Remove the contract and revert both floor edits (10→9). Nothing deployed depends on the test.

## Communication
Recorded in OBJETIVO/ROADMAP checklist corrections (item 5 quota part closed as implemented-and-proven; purge↔DB, WS replay, multi-node hub remain open).
