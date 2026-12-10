# Release — 198 CI repagination Phase A

- Slug: `198-ci-fase-a`
- SemVer (documental): PATCH — CI hardening only; no product/API/version change. No bump in this PR.
- Changelog:
  - `scripts/ci/measure_ci_baseline.py`: reproducible CI wall-time baseline (groups completed PR runs by head SHA).
  - `scripts/ci/check_ci_canaries.py`: static Phase A canaries (required jobs never path-gated, advisory conditionals, nightly schedule, cache save policy, aggregator DEFER marker). Wired into `rust-build`.
  - Rust cache namespaces split per job (`flora-rust-build`, `flora-db-tests`, `flora-e2e-browser`); saves still only on `main` pushes.
  - Baseline snapshot + aggregator DEFER recorded under `.specify/validations/198-ci-fase-a/` and ROADMAP.
- Rollback: revert the merge commit; cache key renames only cause cold caches.
- Communication: PR body; STATE/ROADMAP notes in this PR.

## DEFER (aggregator)
The single `if: always()` aggregator as the only required context is **deferred**: it changes branch protection/required contexts (Tier 4, SWE-only) and GitHub counts `skipped` as success, so it needs the canary proof green in CI plus a SWE protection window. Trigger: canaries green on remote CI + SWE schedules the protection change. Until then the four required contexts stay always-on.
