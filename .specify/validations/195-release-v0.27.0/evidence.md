# Evidence — 195 release bump v0.27.0

- Worktree: `.specify/queue/worktrees/195-release-v027`
- Branch: `chore/195-release-v0.27.0`
- Base: `github/dev` `7a9960071`
- Date: 2026-12-10

| # | Command / action | Observed output | Result |
|---|---|---|---|
| 1 | `cargo metadata --no-deps` | all six packages report `0.27.0` | PASS |
| 2 | `cargo check -p flora-core` | `cargo check: 0 errors, 24 warnings (241 crates)` | PASS |
| 3 | `cargo fmt --all -- --check` | exit 0 | PASS |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | TBD (version bump does not change floors) | TBD |
| 5 | Tag + release workflow | not executed (SWE action after promotion) | `[NV]` |

## Notes
- The only code-level risk is the `flora-search` path dependency pin removal; it makes the release workflow's lockstep check pass on every future bump.
- No schema, API, limit, or gate-floor change.
