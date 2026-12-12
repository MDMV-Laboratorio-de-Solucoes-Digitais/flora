# Release — 209 INBOX delta + must_change_password (spec 191)

- Slug: `209-inbox-delta-mustchange`
- SemVer (documental): MINOR — new auth capability (forced rotation flag + change-password endpoint); no bump in this PR.
- Changelog:
  - `feat(auth)`: local users provisioned by an admin now start with `must_change_password=true` (migration `20261211000001`, default false for everyone else); password login signals the flag and the new authenticated `POST /auth/change-password` rotates the credential (current verified dummy-safe, new under the shared policy, flag cleared atomically).
  - `test(contract)`: `db_password_change_clears_must_change_flag` (full cycle: signal → wrong-current 401 → weak-new 422 → rotate → cleared) in the `auth` leg; floor `auth` 29→30 lockstep (160 total).
  - `docs(inbox)`: delta triage since cycle 208 — the sole new item (Soberania Cloudflare publishing) verified live (308/404), confirmed owned by Autonoma/SWE (Tier-4 credential/deploy), receipt filed in that repo's INBOX; no Tier-4 action executed or simulated.
- Rollback: revert the merge commit (migration is additive with default false; endpoint is additive).
- Communication: PR body; STATE/PROGRESSO notes; receipts in the owning repos' INBOX files.
