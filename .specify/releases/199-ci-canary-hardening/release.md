# Release — 199 CI canary hardening

- Slug: `199-ci-canary-hardening`
- SemVer (documental): PATCH — CI guard hardening only; no bump in this PR.
- Changelog:
  - `check_ci_canaries.py` now parses multiline `needs:` lists, rejects `continue-on-error` in literal/expression/case/comment forms, requires the exact `save-if: ${{ github.ref == 'refs/heads/main' }}` line, rejects workflow-level `paths:` filters, requires a real (non-comment) nightly `schedule:`/`- cron:` pair, rejects step-level `if:` in required jobs, and requires advisory jobs to keep `needs: changes`.
  - Adds `--self-test`: in-memory mutations proving each false-negative encoding is detected.
- Rollback: revert the merge commit.
- Communication: PR body; STATE/ROADMAP notes.
