# Release — 182 (documental 0.37.5 -> 0.37.6)

- Bug `182-gateproof-wait` (FR-001..FR-004): gate-proof verifier now waits
  for undecided check-runs (the live bug) with a 1800s deadline pinned in
  the canonical deploy line; `workflow_dispatch` waits too; token honored
  via GITHUB_TOKEN/GH_TOKEN/GH_ENTERPRISE_TOKEN. Fail-closed unchanged.
- Rollback: revert the merge commit on dev (verifier returns to 600s and
  the pre-182 pending classification; known dev-deploy reds return, no
  security regression in either direction).
- Version bump/tag remain SWE decisions (manifests stay 0.1.0).
