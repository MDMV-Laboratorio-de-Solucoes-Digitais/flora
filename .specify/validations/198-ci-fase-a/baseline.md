# CI baseline — cycle 198 (Phase A snapshot)

- Method: `python3 scripts/ci/measure_ci_baseline.py --limit 50` (completed pull-request runs, grouped by head SHA; wall-clock durations summed per SHA across workflows).
- Sample: 50 runs, 27 unique SHAs, window 2026-12-10..2026-12-10 (single high-velocity day; re-run the script to refresh).
- Result: p50 summed wall = **11.20 min**, mean = 8.95 min, max = 13.87 min.

## Interpretation
- Wall-clock sums overstate runner-minutes when jobs run in parallel, and understate them when a single workflow row hides many jobs. Use this snapshot only for trend comparison with the same method.
- The path-aware design already gates advisory jobs; required jobs always run. The remaining lever is the single aggregator context, which is DEFERRED (see below).

## DEFER — single aggregator (198-ci-fase-a)
- Decision: **DEFER**. Adopting one `if: always()` aggregator as the sole required context changes branch protection (Tier 4, SWE-only) and is unsafe until proven: GitHub counts `skipped` as success, so a vacuous aggregator could go green while running nothing.
- Trigger to revisit: `check_ci_canaries.py` green on remote CI **and** a SWE-scheduled protection window, with planted-red canary proof (docs-only PR skips heavy jobs but aggregator still green with required evidence; a planted failing test makes the aggregator fail; a shared-path PR forces full advisory runs).
- Until then: the four required contexts (`frontend-build`, `rust-build`, `db-tests`, `dependency-review`) remain always-on and non-vacuous per `check_gate_integrity.py`.
