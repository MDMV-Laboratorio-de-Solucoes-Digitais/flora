# Release record — 223 WS resync on lag

## Changelog
- WebSocket hub lag now notifies the affected socket with a `ResyncRequired { skipped }` message; the client responds by running its existing REST catch-up (active channel cursor sync + DM conversation snapshots) instead of silently showing a gap. Server behavior otherwise unchanged (warn log kept; dead socket still closes the loop).

## SemVer
Behavior-preserving protocol addition → **PATCH** proposed at tag time. No version bump in this PR.

## Rollback
Revert the PR: older clients ignore the unknown message type, and the server returns to warn-only lag handling.

## Communication
None operator-facing beyond the fix itself: clients under load no longer miss messages silently. Multi-node hub distribution remains future work (Valkey subscribe/fan-in not yet wired).
