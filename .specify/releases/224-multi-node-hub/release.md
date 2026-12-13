# Release record — 224 multi-node hub

## Changelog
- Realtime hub envelopes now carry a process `origin` and are serializable; when Valkey messaging is enabled, two relay tasks replicate them between API nodes over the `flora:hub:v1` topic (outbound only for locally-originated envelopes, inbound only for remote ones — no echo loops). With messaging disabled, behavior is unchanged.
- `flora-messaging` gains `publish_hub`/`subscribe_hub`; the legacy per-channel publish is untouched.

## SemVer
Additive capability, behavior-preserving single-node → **PATCH** proposed at tag time. No version bump in this PR.

## Rollback
Revert the PR: nodes return to local-only fan-out; the `flora:hub:v1` topic becomes inert.

## Communication
Operator-facing: enabling messaging (`FLORA_MESSAGING__ENABLED` + Valkey URL, as today) now also enables cross-node realtime delivery when more than one API replica shares the Valkey. Presence remains best-effort (per-node counters); Postgres + REST catch-up remain authoritative.
