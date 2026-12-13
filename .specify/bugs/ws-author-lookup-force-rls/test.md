# Test — WS author lookup under FORCE RLS

## New contract
`db_ws_broadcast_carries_sender_name` (`flora-tests/src/contract/websocket.rs`):
real websocket server + two clients — a subscriber (seeded member) subscribes to
the channel (awaiting the `Subscribed` ack before the writer sends), a writer
sends a message; the subscriber must receive the broadcast frame carrying the
writer's display name (`WS 181 Extra`) and the message content. This exercises
the broadcast enrichment plumbing end-to-end under the superuser test pool; the
FORCE-RLS discrimination itself is by construction (see limits below).

## Runs (2026-12-13, disposable PG 18.7, `--ignored --test-threads=1`)
- `contract::websocket::db_` leg: **13 passed / 0 failed** (incl. the new contract).
- `check_gate_integrity.py`: PASS (15 legs / **170** floors).
- `cargo clippy -p flora-api -p flora-tests --all-targets -- -D warnings`: RC 0
  (one unused-import and one `too_many_lines` finding fixed during development).

## Honest limits
- The leg runs under the superuser test pool (same as CI); the `flora_app` readiness
  of this exact path is proven by construction (TenantTx + membership-scoped users
  policy) and by the spec-214 rehearsal pattern, not by a flipped-pool WS run.
  A flipped-pool WS rehearsal is future work alongside the B2 staging canary.
- `[NV]` Remote CI on the PR head and ACR (tríade, collected on the PR).
