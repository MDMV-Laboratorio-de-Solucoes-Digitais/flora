# Release — 200 README/AGENTS drift closing

- Slug: `200-readme-agents-drift`
- SemVer (documental): PATCH — documentation only; no version bump in this PR. Tags/releases remain SWE actions (workspace version stays as-is; `v0.39.0` publication is part of the pending SWE package on PR #772).
- Changelog:
  - `AGENTS.md` rewritten and verified against executable sources (startup RLS-role fail-closed check, wildcard expiry enforced since 2026-11-29, dynamic gate floors instead of copied counts, CI path-policy/canary guards in the local gate order). Inherited from the prior session's working-tree edit; adopted via ledger `inherited_from`.
  - `README.md` CI section no longer hardcodes DB-leg/contract counts (the hardcoded numbers drifted twice: cycle 192 wrote "14 legs / 145", cycle 197 raised the floors to 15/156); the count now lives only in `rust.yml` + `scripts/ci/check_gate_integrity.py`.
- Rollback: revert the merge commit (docs-only; no runtime effect).
- Communication: PR body; STATE/PROGRESSO notes; escalation update on promotion PR #772.
