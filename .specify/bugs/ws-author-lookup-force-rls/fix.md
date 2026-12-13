# Fix — WS author lookup under FORCE RLS

- **Status**: applied (branch `feature/217-ws-author-lookup`, PR pending tríade)

## Change
`flora-api/src/routes/websocket.rs` (broadcast enrichment after persist): the
best-effort author lookup now runs inside `begin_tenant(&state.db_pool, org_id)`
via the existing inherent `PgUserRepository::find_by_id_in_tx`, instead of the
pool-direct `find_by_id`. The transaction is rolled back after the read
(read-only). Failure at any step keeps the previous best-effort degradation
(warn + `sender_name: null`), so behavior under the default superuser pool is
identical and under `flora_app` the author now resolves whenever the sender is
a member of the session org (always true for an authenticated WS session).

Also removes the now-unused `UserRepository` trait import in that module
(`find_by_id_in_tx` is inherent). No other handler, payload, or hub behavior
changed. Floors: websocket leg 12→13 (new contract), oracle total 169→170.

## Preserved behavior
- Persist flow, hub publish, Valkey publish: untouched.
- Lookup failure semantics: warn + null enrichment, exactly as before.
