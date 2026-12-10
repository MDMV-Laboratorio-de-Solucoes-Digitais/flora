# Evidence — 198 CI repagination Phase A

- Worktree: `.specify/queue/worktrees/198-ci-fase-a`
- Branch: `feat/198-ci-fase-a`
- Base: `github/dev` `b395179f6`
- Date: 2026-12-10

| # | Command / action | Observed output | Result |
|---|---|---|---|
| 1 | `python3 scripts/ci/check_ci_canaries.py` | `ci-canaries: PASS` (5 ok lines) | PASS |
| 2 | `python3 scripts/ci/measure_ci_baseline.py --limit 50` | `runs=50 unique_shas=27`, `p50_summed_wall_minutes=11.20`, mean 8.95, max 13.87 | PASS |
| 3 | `python3 scripts/ci/check_ci_path_policy.py` | `ci-path-policy: PASS (10 checks)` | PASS |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | `all 15 db contract floors intact (156 total)` | PASS |
| 5 | `python3 scripts/ci/check_deploy_workflows.py` (+ `--self-test`) | `deploy-workflows: PASS`; `deploy-workflow-self-test: PASS` | PASS |
| 6 | Remote CI on the PR head (incl. new canary step in `rust-build`) | pending at PR creation | `[NV]` |

## Notes
- No required context, protection, secret, or deploy-semantics change: the four required jobs stay always-on; only advisory conditioning is asserted, rust-cache namespaces are split per job, and saves remain `main`-only.
- The single `if: always()` aggregator is DEFERRED with trigger recorded in `baseline.md`/ROADMAP (canary green on remote CI + SWE protection window).
