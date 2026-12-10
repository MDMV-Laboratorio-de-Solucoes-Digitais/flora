# ADR-0009 — Rate-limit topology per deployment profile

- **Status:** accepted
- **Date:** 2026-12-10
- **Deciders:** Flora maintainers
- **Context cycle:** 193

## Context

`flora-api` applies HTTP rate limits per endpoint class (login, password login,
refresh, invite, bootstrap, general) keyed by resolved client IP. Until cycle
193 the router always built `RateLimiterState::default()`: an in-process
`HashMap` sliding window. `with_optional_valkey` existed but was never called,
so configuring Valkey had no effect on rate limiting — and the seeded Seed
profile (no Valkey) could not share counters across nodes.

Two latent defects mattered once the Valkey path is wired:

1. `INCR` and `EXPIRE` were separate commands. A failure between them leaves a
   counter without TTL, which blocks that key until an operator deletes it.
2. Expired in-memory buckets were pruned only when the same key was hit again,
   so every client IP ever seen stayed in memory forever.

## Decision

1. **Seed (no Valkey):** one in-process `RateLimiterState` per node, sliding
   window, with a prune trigger (`IN_MEMORY_PRUNE_THRESHOLD`) that removes
   empty buckets honouring each bucket's own window. Live buckets are never
   evicted, so memory stays bounded by distinct recent keys, not by a hard cap.
2. **Sprout/Grove (Valkey configured):** when `AppState` has a Valkey
   connection (`FLORA_MESSAGING__ENABLED=true` and reachable `valkey_url`), the
   router passes it to `RateLimiterState::with_optional_valkey`; counters live
   in `ratelimit:*` keys shared by every API node behind the same Valkey.
3. **Atomicity:** the Valkey path uses a single `EVAL` script that increments,
   sets the TTL on first hit, and repairs a key that lost its TTL. A Valkey
   error falls back to the in-memory window with a warning (§Side effects rule:
   optional capability must never fail the request path).
   Each Valkey call is bounded by `VALKEY_CHECK_TIMEOUT` (100 ms); after a
   failure the path is skipped for `VALKEY_COOLDOWN` (5 s) so an outage costs
   one timeout instead of one per request. Both windows are fixed per key,
   anchored at the first hit, while the fallback is a true sliding window — up
   to one extra budget can pass across a boundary, the usual Redis trade-off.
4. **Unknown topology is not assumed:** with `FLORA_APP__TRUSTED_PROXY_HOPS=0`
   forwarding headers are ignored (peer-only), so a reverse proxy in front must
   be declared explicitly; otherwise every client shares the proxy bucket.

## Consequences

- Seed keeps zero extra infrastructure and the same limits.
- Multi-node deployments get consistent limits without new configuration knob
  beyond the existing messaging/Valkey profile.
- In-memory growth is pruned at a threshold instead of growing with every IP
  ever seen; a stale counter can no longer lock a key permanently.
- The Valkey path is covered by the `ratelimit` CI leg (compose profile
  `realtime` locally, `valkey` service in `db-tests`).

## Alternatives considered

- **Always Valkey:** rejected; Seed must not require Valkey (ADR-0001).
- **Keep separate `INCR`/`EXPIRE`:** rejected; permanent-lockout risk.
- **Per-key background cleanup task:** rejected; extra lifecycle wiring for a
  fallback that only needs a threshold prune; capacity-triggered pruning is
  deterministic and testable.

## Amendment — 2026-12-10 (cycle 194)

- **Degraded mode is observable.** When Valkey is configured and a call fails
  or times out, `/metrics` exposes `flora_ratelimit_valkey_fallbacks_total`
  (counter), incremented once per failure event — the same point that arms the
  5 s cooldown. Requests that skip Valkey during the cooldown do not increment
  it. Operators can alert on a sustained increase to detect per-node in-memory
  fallback after a Valkey outage. No limits, windows, config keys, or
  migrations change.
