# Release record — 217 load generator via GitHub Actions

## Changelog
- New manual-only `load-staging.yml` workflow: runs the unmodified spec-210 fail-closed harness from a standard GitHub-hosted runner (free for this public repo) against staging, with the org-scoped token supplied only via the `FLORA_LOAD_TOKEN` secret and results uploaded as an artifact.
- `scripts/load/README.md` documents the Actions generator path: caps attestation (`docker stats`), token provisioning, dispatch inputs, and the unchanged labeling rule.

## SemVer
CI/tooling-only change → **PATCH** proposed at tag time. No version bump in this PR (tag act remains the SWE's — combined `0.40.0` decision Q3).

## Rollback
Delete `.github/workflows/load-staging.yml` and the README section. The harness itself is untouched; no state depends on the workflow existing.

## Communication
Operator-facing: creating the `FLORA_LOAD_TOKEN` secret and attesting staging caps are the only prerequisites; both are spelled out in the README section. No production target is reachable from this workflow (harness denylist).
