# Bug assessment — gate-proof verifier never waits on push

- **Report**: docker-staging `build-and-push` failed on every dev push since
  the gate-proof slice (#700) landed: 2026-12-08 18:37Z, 18:51Z, 20:01Z
  (run 48148900448, job 147770328613). Log: `proof poll: 1 attempt(s),
  deadline 0s`, errors `missing proof status gate-proof/<tree>/rust-build`
  + `latest check-run ... status='in_progress'`.
- **Reproduction**: the run log shows `proof poll: 1 attempt(s), deadline
  600s` — the wait policy DID engage (`GH_TOKEN` fallback works), but
  `poll_for_proof` exited after one attempt because `is_pending()` only
  matched the markers `missing proof status` and
  `no completed/success check-run`; the still-running jobs also produce
  `latest check-run ... status='in_progress'` lines, which matched
  neither marker, so `all(...)` was false and the poll stopped.
- **Root causes**: (1) `is_pending` did not classify undecided
  (`in_progress`/`queued`/`pending`) check-runs as pending — the live
  bug; (2) even with (1) fixed, the 600s ceiling races the slowest proof
  under queue latency (rust-build/db-tests took ~4.3 min runtime on
  2026-12-08 20:01Z; any queue delay pushes past 600s), and
  `workflow_dispatch` never waited at all.
- **SE authorization**: Tier-4 deploy slices were authorized in prior cycles
  (ledger handoffs 18:38Z/18:52Z: gate-proof accepted; remaining slices
  queued). This fix does not weaken the proof — it makes the verifier
  actually wait for proofs that the required CI publishes.
