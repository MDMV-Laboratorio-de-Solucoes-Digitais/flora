# Release — 202 holdout surplus audit + fixes

- Slug: `202-holdout-drain`
- SemVer (documental): PATCH — security fixes + test adaptations; no version bump in this PR.
- Changelog:
  - `fix(auth)`: `POST /auth/refresh` now rechecks session membership (non-nil org) before rotating — a removed member can no longer mint a fresh token (holdout findings; SessionExpired/401).
  - `fix(oidc)`: ID-token verification now requires the header `alg` to match the JWK-declared `alg` when present (allowlisted-but-undeclared algorithms rejected).
  - `test(contract)`: new `db_refresh_after_membership_removal_rejected` regression in the `auth` leg; `seed_user_org` now also seeds membership; DB floor `auth` 28→29 lockstep in `rust.yml` + `FLOORS` + AGENTS count (157 total).
  - `test(holdout)`: login/callback cookie tests run against the mock IdP discovery (no longer dead-issuer) and are un-ignored; logout test aligned to delivered contract (`id_token_hint` column, `end_session_url` key); stale ignore reasons refreshed. Full holdout suite re-executed green on current dev (plain 6/6, PG18 ignored 9/9).
  - Equivalence audit recorded: preserved `impl/flora-holdout` content already landed via #747 — branch/worktree left untouched as historical duplicate (ledger updated).
- Rollback: revert the merge commit (fixes are localized; test adaptations revert cleanly with them).
- Communication: PR body; STATE/PROGRESSO notes; `docs/holdout-ws8-verification.md` annex.
