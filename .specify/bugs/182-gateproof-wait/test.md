# Bug test — 182 gate-proof wait window

Local: `check_gate_proof.py --self-test` PASS (incl. the faithful
live-shape regression: missing proof + `in_progress` lines poll until
complete; completed-failure fail-fast; GH_TOKEN-only/`workflow_dispatch`
wait policy; live-shape is_pending regression);
`check_deploy_workflows.py` + `--self-test` PASS (incl. wait-pin mutation);
`check_gate_integrity.py` PASS; `check_ci_path_policy.py` PASS.
Remote: PR required checks SUCCESS on final head; the push-to-dev
docker-staging run after merge is the live proof that the verifier now
waits (expected: poll attempts > 1 or immediate PASS with proofs already
landed, then image build + webhook steps proceed).

- 182b regression `proof from earlier successful run`: proof published by
  run 123, latest same-SHA run is 999 (also successful) -> PASS; the
  pre-existing `target_url run id from another run` negative (999 not
  among successful runs) still fails.

- Final live proof (2026-12-09T00:57Z): push run 48199829200 on
  `dev@5ccc989d6` — verifier polled 11 attempts and PASSed, image
  build + Coolify webhook proceeded, run completed/success. The
  48155718036 rerun path was not needed.

- 182c regression: transient mismatch (proof run still in_progress in
  the snapshot, newer success run present) is pending and PASSes once
  settled; stable foreign-run mismatch still FAILs immediately
  (pre-existing `target_url run id from another run` negative).

- 182c live proof (2026-12-09T01:29Z): push runs 48204653000 (api) and
  48204652971 (web) on `dev@c56a309e1` both PASSed the gate proof
  (10 poll attempts each) and completed/success — the web workflow that
  failed on the transient snapshot at 00:57Z now deploys cleanly.
