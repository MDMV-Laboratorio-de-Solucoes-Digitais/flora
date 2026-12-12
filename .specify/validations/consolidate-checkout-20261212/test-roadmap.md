# Test roadmap — consolidate inherited checkout docs (2026-12-12)

Scope: docs-only consolidation of the inherited local checkout
(`dev@492bed37e0` + 439 remote commits merged at `69aef08b12`).
Files: `AGENTS.md`, `OBJETIVO.md`, `ROADMAP.md`, two `.specify/memory/INBOX-*.md`.
No production code, workflow, gate, floor, or config change.

| # | Step | Expected | Automatable |
|---|---|---|---|
| 1 | `git diff --stat github/dev...HEAD` lists only the 5 docs paths (+ this validation dir) | no `.rs`, workflow, or config drift | yes |
| 2 | `python3 scripts/ci/check_gate_integrity.py` on the exact head | PASS, exit 0 (15 legs / 167 floors) | yes |
| 3 | `check_ci_path_policy.py`, `check_ci_canaries.py --self-test`, `check_deploy_workflows.py --self-test` | all PASS | yes |
| 4 | No conflict markers (`<<<<<<<`) in the 5 docs paths | empty grep | yes |
| 5 | Remote CI (`rust-build`, `db-tests`, `frontend-build`) green on the PR head | all required SUCCESS | yes (watcher) |

Rollback: close the PR without merging (nothing lands), or revert the merge commit on `dev`.
