# Evidence — 199 CI canary hardening

- Worktree: `.specify/queue/worktrees/199-ci-canary`
- Branch: `feat/199-ci-canary-hardening`
- Base: `github/dev` `562ee4e83`
- Date: 2026-12-10

| # | Command / action | Observed output | Result |
|---|---|---|---|
| 1 | `python3 scripts/ci/check_ci_canaries.py` | `ci-canaries: PASS` (5 invariant groups) | PASS |
| 2 | `python3 scripts/ci/check_ci_canaries.py --self-test` | `ok clean tree passes` + 8/8 mutations detected (multiline needs, coe expression, coe comment, widened save-if, workflow paths, schedule-in-comment, step if:, advisory needs removed) | PASS |
| 3 | `python3 scripts/ci/check_ci_path_policy.py` | `ci-path-policy: PASS (10 checks)` | PASS |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | `all 15 db contract floors intact (156 total)` | PASS |
| 5 | `python3 scripts/ci/check_deploy_workflows.py` (+ `--self-test`) | PASS / PASS | PASS |
| 6 | Remote CI on the PR head (canary step inside `rust-build`) | pending at PR creation | `[NV]` |

## Notes
- No workflow semantics, required context, protection, secret, or floor change: only the guard script (already wired into `rust-build` by #768) is hardened.
- Residual parser limits are documented in the script docstring; the self-test covers the encodings the #768 ACR proved reachable.
