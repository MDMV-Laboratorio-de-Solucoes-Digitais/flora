# Bug assessment — WS author lookup under FORCE RLS

## Current behavior
The WebSocket broadcast enrichment resolves the message author with a pool-direct
`PgUserRepository::find_by_id` (`flora-api/src/routes/websocket.rs:629`). Under the
legacy superuser pool this works; under the ADR-0006 step-2 pool (`flora_app`,
NOBYPASSRLS, FORCE RLS on `users`) a pool query with no tenant GUC can never satisfy
the `users` policy (membership in the GUC org), so the lookup always returns `None`
and every realtime broadcast loses `sender_name`/`sender_avatar_url` (best-effort
degradation, so nothing errors visibly).

## Expected behavior
Author enrichment resolves the sender's display name/avatar under any pool role,
using the session's verified organization as the tenant bound — the same pattern the
message persistence half of the same handler already uses (`persist_ws_message_in_tx`).

## Preserved behavior (must not change)
- Best-effort semantics: lookup failure still degrades to `sender_name: null` with a warning, never blocks or fails the message broadcast.
- Persisted message flow, hub publish, and Valkey publish are untouched.
- Under the default superuser pool the resolved author is identical to today.

## Evidence
- `flora-api/src/routes/websocket.rs:627-639` — pool-direct `find_by_id` after persist.
- `specs/214-rls-runtime-activation/converge.md` — residual named at spec-214 close.
- `PgUserRepository::find_by_id_in_tx` already exists (`flora-core/src/repositories/user_repository.rs:55`).
