# Analyze 217 — spec → plan → tasks consistency (read-only gate)

## Coverage
| FR | Plan step | Task | Covered |
|---|---|---|---|
| FR-001 | 1 | T001 | yes |
| FR-002 | 1 | T001 | yes |
| FR-003 | 1 | T001 | yes |
| FR-004 | 1 | T001 | yes |
| FR-005 | 1 | T001 | yes |
| FR-006 | 2 | T002 | yes |
| FR-007 | 4 | T004 | yes |

Every FR maps to a task; no orphan scope. Evidence (T003) supports FR-007's runtime side.

## Order check
Workflow (T001) → runbook (T002) → refusal evidence (T003) → gates (T004) → PR (T005). T003 depends only on the unchanged harness; T004 depends on T001 file existing for validators.

## Ambiguities resolved here
- Input types: `number` inputs render as strings in env — harness integer validation enforces caps regardless, so out-of-range dispatch values fail closed (exit 2) rather than executing.
- Concurrency: single group without cancellation serializes manual runs and never aborts a live load mid-flight (consistent with deploy-workflow posture).
- The workflow file must not contain any of the four deploy webhook secret names (deploy validator scans non-SPEC workflows for those) — it uses only `FLORA_LOAD_TOKEN`.

## Risks
- Third-party action supply chain (`grafana/setup-k6-action@v1`): major-pin consistent with every other action in this repo; first dispatch is the proof (A1 in shape).
- A dispatch against staging without caps attestation would be bounded-smoke evidence — mitigated by runbook labeling rule, never by code (attestation is operator-attested by design of spec 210).
- Runner egress/IP allowlist: fails loudly at connection level (documented in shape).

## Verdict
Consistent. Proceed to taskstoissues (R6: `217-T001`… keys) and implementation.
