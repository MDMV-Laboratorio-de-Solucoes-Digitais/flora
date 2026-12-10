# Evidence — 196 release bump v0.39.0

- Worktree: `.specify/queue/worktrees/196-release-v039`
- Branch: `chore/196-release-v0.39.0`
- Base: `github/dev` `57d8c6644` (merge base after #762)
- Head at evidence: `20c5af91a` (docs fix follows in the next commit)
- Date: 2026-12-10

| # | Command / action | Observed output | Result |
|---|---|---|---|
| 1 | `cargo metadata --no-deps` | all six packages report `0.39.0` | PASS |
| 2 | `cargo check -p flora-core` | `Finished dev profile`; all six packages at 0.39.0 | PASS |
| 3 | `cargo fmt --all -- --check` | exit 0 | PASS |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | `gate-integrity: PASS ... all 15 db contract floors intact (156 total)` | PASS |
| 5 | Release workflow lockstep replay for `v0.39.0` | `jq -e` returned `true` (6 packages, 0 mismatched); `v0.27.0` returns `false` | PASS |
| 6 | Tag + release workflow | not executed (SWE action after promotion) | `[NV]` |

## Notes
- This supersedes `195-release-v0.27.0`, which was never tagged: 0.27.0 was already used by cycle 150 and sits below the documented 0.38.0 line.
- No schema, API, limit, or gate-floor change.
