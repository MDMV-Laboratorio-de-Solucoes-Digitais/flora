# Release record — 221 bootstrap FORCE-safe

## Changelog
- New SECURITY DEFINER functions (migration `20261213000002`): `flora_bootstrap_first_tenant` (atomic first-installation creation, advisory lock + guard + all inserts), `flora_count_non_system_organizations`, and `flora_replace_password_hash_unconditional`.
- `POST /bootstrap`, `GET /bootstrap/status`, and the startup administrator-password recovery now run through those functions, so they keep working after the pool flips to `flora_app` under FORCE RLS. Startup probe now requires 14 secdef functions; role-bootstrap script grants updated.
- Behavior preserved: same responses, statuses, atomicity, and recovery semantics; wildcard selector remains expired/rejected (ADR-0007).

## SemVer
Security hardening, behavior-preserving → **PATCH** proposed at tag time. No version bump in this PR.

## Rollback
Before the flip: revert the PR (migration is append-only in history but removing the functions with their call sites is safe pre-flip). After the flip: unflip the pool per runbook — never drop functions in use.

## Communication
Operator-facing: none today (bypass pool). This is a prerequisite for the RLS runtime flip — after it lands, first-installation bootstrap and env-based password recovery survive the flip. The flip itself remains a staged SWE act (staging canary first).
