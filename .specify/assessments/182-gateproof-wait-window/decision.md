# Decision — 182 gate-proof wait window

Veredito: go

Bug (CORREÇÃO): since the Tier-4 gate-proof slice (#700) merged, every
dev push's docker-staging deploy fails at the verifier with a 0s deadline
(token-variable mismatch), and the 600s ceiling races queued proofs.
Staging deploys have been red since 18:37Z; if #703 promotes as-is, the
production `main` deploy faces the same wall (rerun-only workaround).
Diagnosis (live log, run 48148900448): the wait DID engage (deadline
600s, GH_TOKEN fallback works) but `is_pending` rejected the
`status='in_progress'` lines, so the poll exited after 1 attempt. Fix:
classify undecided check-runs as pending (fail-fast preserved on any
completed failure), raise/pin the deadline at 1800s, include
workflow_dispatch, and keep everything fail-closed (no proof -> no
deploy, unchanged acceptance semantics).

DoD: verifier waits on push/workflow_dispatch with GH_TOKEN set
(self-test regression), canonical line pinned in all four deploy
workflows and enforced by check_deploy_workflows, and the first
post-merge dev push shows build-and-push proceeding past the gate-proof
step (live proof; rerun of the 20:01Z run is the fallback evidence if the
push timing doesn't reproduce the race).
