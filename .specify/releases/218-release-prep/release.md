# Release record — 218 release prep automático no merge em main

## Changelog
- New `release-prep.yml` workflow: on every merge to `main` (or manual dispatch) it derives the suggested next version (Cargo source of truth + last tag + `cog bump --auto --dry-run`) and the batch changelog as a draft artifact, and runs `cog check` over the tagged range. It never pushes, tags, or releases.
- New minimal `cog.toml` (`tag_prefix = "v"`, remote changelog template for this repo) shared by local runs and the workflow.

## SemVer
CI/tooling-only change → **PATCH** proposed at tag time. No version bump in this PR; the pending `0.40.0` bump/tag sequence (Q3) is unaffected — in fact the first prep run after the next promotion will bootstrap-suggest `v0.40.0` from the Cargo version, matching the intended first tag.

## Rollback
Delete `.github/workflows/release-prep.yml` and `cog.toml`. Nothing depends on them: no tags, commits, or releases are created by the workflow.

## Communication
Operator-facing: after this lands, each promotion merge to `main` yields a `release-prep` artifact with the suggested tag and changelog draft; releasing remains bump (if needed) + human tag, exactly as today. No new secrets.
