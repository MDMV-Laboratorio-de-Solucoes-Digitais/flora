# Evidence — 216 concurrent quota proof (2026-12-13)

Roadmap: `test-roadmap.md`. Venue: disposable PostgreSQL 18.7 container (tmpfs,
`flora_verify_214` on 127.0.0.1:55432), `--ignored --test-threads=1` per leg.

| Step | Observed | Result |
|---|---|---|
| 1 files leg | `test result: ok. 10 passed; 0 failed` — incl. `db_quota_concurrent_uploads_serialize ... ok` | PASS |
| 2 concurrency rounds (in-contract) | 4 simultaneous 6-byte uploads vs 10-byte quota, ×3 fresh tenants: exactly 1×201 + 3×413 `file_too_large` per round; 1 persisted item; 1 stored blob; 0 `.tmp` orphans (asserted inside the contract) | PASS |
| 3 gate oracle | `gate-integrity: PASS` — 15 legs / **169** floors intact, exit 0 | PASS |
| 4 fmt/clippy | `cargo fmt --check` OK; clippy `-D warnings` on flora-core/flora-api/flora-tests RC 0 (after extracting two test helpers for `too_many_lines`) | PASS |

Conclusion: the ordered advisory locks in `create_with_quota_on` serialize
SUM+INSERT correctly under true HTTP-level concurrency — no implementation fix was
needed (FR-005 trigger not fired). The Seed checklist item (5) quota-concurrency
residual is closed as implemented-and-proven; purge↔DB, WS replay, and multi-node
hub remain open. `[NV]` Remote CI on the PR head and ACR (tríade, collected on the PR).

Teardown: disposable PG container removed after the run.
