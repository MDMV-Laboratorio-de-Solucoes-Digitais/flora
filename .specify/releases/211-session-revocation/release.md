# Release — 211 revogação de sessões na troca de senha (spec 193)

- Slug: `211-session-revocation`
- SemVer (documental): MINOR — hardening do endpoint da spec 191 (mesma superfície HTTP); no bump in this PR.
- Changelog:
  - `feat(auth)`: successful `POST /auth/change-password` now revokes every other session of the user before rotating (new `SessionRepository::revoke_all_for_user_except_jti`; the rotating session stays valid) and `replace_password_hash` became a compare-and-swap on the verified current hash — closing the v1 limitation documented in spec 191 and the verify→replace race advisory from the #795 review. HTTP response unchanged.
  - `test(contract)`: `db_password_change_revokes_other_sessions` (two live sessions → rotate via B → A gets 401 on refresh, B refreshes, exactly one active session; direct CAS asserts) in the `auth` leg; floor `auth` 30→31 lockstep (161 total).
- Rollback: revert the merge commit (trait changes are internal; single caller each).
- Communication: PR body; STATE/PROGRESSO notes.
