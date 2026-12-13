# Analyze 215 — spec → plan → tasks consistency (read-only gate)

## Coverage
| FR | Plan step | Task | Covered |
|---|---|---|---|
| FR-001 | 1 | T001 | yes |
| FR-002 | 2 | T002 | yes |
| FR-003 | 3 | T003 | yes |
| FR-004 | 2 (validator run) | T002, T005 | yes |
| FR-005 | 4 | T004 | yes |
| FR-006 | 1 | T001 | yes |

Every FR maps to ≥1 task; every task maps to an FR or the delivery gate (T006). No orphan scope.

## Order check
Audit table (T001, docs) → workflow cache (T002) → Dockerfile mounts (T003) → local cache proof (T004) → gates/evidence (T005) → PR (T006). Acyclic: T004 needs T003; T005 needs T002/T003 diffs frozen.

## Ambiguities resolved here
- Cache ref naming: `<image-repo>:buildcache` per image (`flora`/`flora-web`), never an env or SHA tag — avoids colliding with the validator's tag rules and with deployable tags.
- Cache scope honesty: FR-005 proof is on the local host architecture; production arm64 cache benefit is inferred from identical BuildKit mechanics, labeled as such in evidence (venue declared).
- The operational Coolify reconfiguration is deliberately *not* a task in this spec: it depends on FR-001's audit outcome and is an SWE act (decision matrix item 2, contingent on item 1).

## Risks
- Validator pins workflow text: adding `cache-from/to` lines could trip exact-match rules — T002 includes running the validator before proceeding; if it rejects, stop and re-shape rather than weakening the validator.
- Cache mounts + `COPY . .` interplay on the API Dockerfile: the `target` mount must not shadow source files; the proof build (T004) catches a broken layout.
- Registry cache poisoning/staleness: `mode=max` exports all layers; content-addressed layers keep this safe for same-Dockerfile rebuilds.

## Verdict
Consistent. Proceed to taskstoissues (R6: `215-T001`… keys) and implementation.
