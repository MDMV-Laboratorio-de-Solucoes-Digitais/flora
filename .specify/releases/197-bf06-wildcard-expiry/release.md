# Release — 197 BF-06 wildcard expiry

- Slug: `197-bf06-wildcard-expiry`
- SemVer (documental): MINOR — security behavior change (expired selector rejected). The next tagged release remains SWE's decision; no version bump in this PR.
- Changelog:
  - `FLORA_BOOTSTRAP__ADMIN_EMAIL=*` is rejected after 2026-11-29 (ADR-0007) in config validation, startup password application and password login. Config validation error text is generic (no values echoed).
  - Exact-email bootstrap recovery is unchanged.
- Rollback: revert the merge commit. Re-enabling `*` after the ADR date would require a new portaria, not a revert silently.
- Communication: PR body; STATE/ROADMAP/AGENTS notes in this PR.
