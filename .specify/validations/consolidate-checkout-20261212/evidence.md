# Evidence — consolidate inherited checkout docs (2026-12-12)

Base head: `69aef08b12` (merge of `github/dev@ab21396184` into the consolidated local `dev`).
All steps executed locally before the PR; remote CI is collected by the watcher after opening.

| Step | Command | Observed | Result |
|---|---|---|---|
| 1 | `git diff --stat github/dev...HEAD` | only `AGENTS.md`, `OBJETIVO.md`, `ROADMAP.md`, 2×INBOX (374 insertions, 127 deletions vs pre-consolidation base) | PASS |
| 2 | `python3 scripts/ci/check_gate_integrity.py` | `gate-integrity: PASS` — 4 required jobs non-vacuous, all 15 db contract floors intact (**167 total**), exit 0 | PASS |
| 3 | `check_ci_path_policy.py` / `check_ci_canaries.py --self-test` / `check_deploy_workflows.py --self-test` | `ci-path-policy: PASS (10 checks)`; canary mutations all detected; `deploy-workflow-self-test: PASS` | PASS |
| 4 | `grep -rn '<<<<<<<'` on the 5 docs paths | no matches | PASS |
| 5 | Remote CI on PR head | collected after PR creation (watcher) | pending at writing |

Conflict resolution notes: INBOX files were add/add — the inherited local copies were a strict
subset of the remote versions (0 unique lines), so the remote text was kept losslessly.
`AGENTS.md` took the remote (cycle-231) version as base plus a dated consolidation section
with the local-only items still valid in the merged tree (holdout outside floors, path-policy
sync rule, focused test commands, minter path, lefthook note, FLOORS=167 discrepancy flag).

`[NV]` Remote CI on the final PR head, Forgejo mirror of this branch, and any production state.
