# Test roadmap — 198 CI repagination Phase A

- Slug: `198-ci-fase-a`
- Scope (SWE-authorized Phase A; aggregator deferred): versioned CI baseline measurement, static canary guard for the path-aware CI invariants, per-job rust-cache namespaces (save only on `main`), and a documented DEFER for the single `if: always()` aggregator. No required-context, protection, secret, or deploy change.
- Preconditions: `gh` authenticated for the baseline script (read-only run list); otherwise all checks are local/static.

| # | Action | Expected | Automatable |
|---|---|---|---|
| 1 | `python3 scripts/ci/check_ci_canaries.py` | PASS (Phase A invariants) | yes |
| 2 | `python3 scripts/ci/measure_ci_baseline.py --limit 50` | prints grouped p50/mean/max wall minutes | yes (needs gh) |
| 3 | `python3 scripts/ci/check_ci_path_policy.py` | PASS (unchanged) | yes |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | PASS 15 legs / 156 | yes |
| 5 | `python3 scripts/ci/check_deploy_workflows.py` (+ `--self-test`) | PASS | yes |
| 6 | Remote CI on the PR head | required checks green | provider |

Rollback: revert the merge; cache namespaces revert to the shared key (cold caches only).
