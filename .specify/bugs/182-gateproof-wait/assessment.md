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


## Addendum 2026-12-08T20:38Z — second defect (live run 48155718036)

After #704 merged, the push-to-dev staging run still failed — but now
after polling correctly (4 attempts, deadline 1800s). New failure line:
`frontend-build: proof target_url run 48155717998 does not match
check-run run(s) ['48155732581']`. The proof was published by the push
run `48155717998` (successful, same SHA); the *latest* check-run is the
PR-merge run `48155732581` (started 4s later, also successful). The
run-id cross-check compared against only the latest run, so a valid
proof from an earlier successful run was rejected — and the mismatch
line is not pending, so the poll failed fast instead of waiting for
rust-build/db-tests proofs.

Fix (182b): accept the proof when its run id belongs to ANY completed/
success run of the job on this SHA. Still fail-closed: the publishing
run must be a real successful run for this job+SHA; a proof pointing at
an unrelated or failed run still fails. Regression case
`proof from earlier successful run` in the self-test.


## Addendum 2026-12-09T01:06Z — third defect (live run 48199829221)

The sibling web-staging run on `5ccc989d6` (the same push whose API run
48199829200 succeeded) failed at 00:57:14Z in its final poll snapshot:
`rust-build: proof target_url run 48199829016 does not match check-run
run(s) ['48199834360']`. The proof had just been published by run
48199829016, but that run's check-run did not yet read
completed/success in the snapshot while the newer PR-triggered run
48199834360 already did. The mismatch line is not pending, so the poll
failed fast 2 seconds before the API run's identical check passed.

Fix (182c): when the publishing run is present among same-SHA runs but
not yet completed/success, the mismatch is classified `not yet
decidable` (pending) and the poll re-checks; a stable mismatch
(publishing run completed and absent from the successful set) still
fails immediately. Regression: transient shape polls to PASS; foreign
run (999) still fails fast.
