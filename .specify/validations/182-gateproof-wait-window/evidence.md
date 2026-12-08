# Evidence — 182 gate-proof wait window

Executed 2026-12-08 in worktree `.specify/queue/worktrees/182-gateproof-wait-window`
(fix/182-gateproof-wait-window) at dev@a061cf010 + fix. Live-log root cause
from run 48148900448 (job 147770328613): `proof poll: 1 attempt(s), deadline
600s` at 20:02:52Z while rust-build ran until 20:05:44Z — the wait engaged
but `is_pending` rejected the `status='in_progress'` lines.

| Step | Command / action | Observed | PASS/FAIL | Capture |
|---|---|---|---|---|
| 1 live root cause | `gh run view 48148900448 --log` + check-runs API | deadline 600s, 1 attempt; proofs landed 20:03-20:05Z (gate-proof statuses pass on #703) | [EV] diagnosis | GitHub run URL in PR body |
| 2 self-test | `python3 scripts/ci/check_gate_proof.py --self-test` | PASS (faithful live-shape regression: missing+in_progress -> poll -> complete; fail-fast on completed failure; 1800/workflow_dispatch; GH_TOKEN-only) | PASS | terminal |
| 3 deploy oracle | `check_deploy_workflows.py` + `--self-test` | PASS (incl. new `wait pin removed` mutation) | PASS | terminal |
| 4 other gates | `check_gate_integrity.py`; `check_ci_path_policy.py`; py_compile | PASS 13/135; PASS 10 checks; OK | PASS | terminal |
| 5 env probe | GH_TOKEN=x -> default_wait_seconds(push/workflow_dispatch/pull_request) | 1800 / 1800 / 0 | PASS | terminal |
| 6 remote | PR required checks + independent ACR | recorded on the PR | see PR | GitHub URL |
| 7 live post-merge | first dev push build-and-push (or rerun of 48148900448) | pending merge | [NV] until then | run URL post-merge |

No UI surface: browser capture dispensed (CI scripts/workflows only).
