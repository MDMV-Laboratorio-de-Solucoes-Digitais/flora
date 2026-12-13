# Release record — 220 pool-direct sessions

## Changelog
- Removed dead pool-direct session surface: `SessionRepository::{find_by_id, find_active_by_user_id, update_last_activity, revoke_all_for_user, revoke_for_user_and_organization, clean_expired}` plus the dead `SessionService::{revoke_all_sessions_for_user, update_last_activity}` wrappers (zero live callers; the one test-only consumer assertion now queries directly). No behavior changes on any live path.

## SemVer
Refactor/cleanup, behavior-preserving → **PATCH** proposed at tag time. No version bump in this PR.

## Rollback
Revert the removal commits; no data, migration, or runtime state depends on the removed methods.

## Communication
None operator-facing: no endpoint, response, or behavior changes. Internal API surface shrinks; future janitor/activity-touch features must be re-added FORCE-safe (secdef/TenantTx pattern from spec 214).
