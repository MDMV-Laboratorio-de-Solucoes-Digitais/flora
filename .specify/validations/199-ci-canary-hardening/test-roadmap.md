# Test roadmap — 199 CI canary hardening

- Slug: `199-ci-canary-hardening`
- Scope: close the false-negative encodings found by the #768 ACR (F1) in `scripts/ci/check_ci_canaries.py`: multiline `needs:` lists, `continue-on-error` expression/case/comment forms, exact `save-if:` matching, workflow-level `paths:`, schedule surviving only in comments, step-level `if:` in required jobs, and advisory `needs:` removal. Adds a `--self-test` mutation suite. No workflow semantics, context, protection, or floor change.
- Preconditions: none beyond python3 stdlib.

| # | Action | Expected | Automatable |
|---|---|---|---|
| 1 | `python3 scripts/ci/check_ci_canaries.py` | PASS on the real tree | yes |
| 2 | `python3 scripts/ci/check_ci_canaries.py --self-test` | every mutation detected (exit 1 per mutation, reported PASS) | yes |
| 3 | `python3 scripts/ci/check_ci_path_policy.py` | PASS (unchanged) | yes |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | PASS 15 legs / 156 | yes |
| 5 | `python3 scripts/ci/check_deploy_workflows.py` (+ `--self-test`) | PASS | yes |
| 6 | Remote CI on the PR head (canary step inside `rust-build`) | required green | provider |

Rollback: revert the merge; the script is additive.
