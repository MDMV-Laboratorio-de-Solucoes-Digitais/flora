# Validation — 217 load generator via GitHub Actions

**Approved** (2026-12-13, autonomous cycle under assessment 217 `Verdict: go` + SWE decision Q6).

| FR | Verdict | Evidence |
|---|---|---|
| FR-001 dispatch-only workflow, capped inputs | PASS | `load-staging.yml` inspected: no push/PR/schedule trigger; defaults 5/30/40 inside harness caps |
| FR-002 standard runner, timeout, least permissions | PASS | `ubuntu-latest`, timeout 15m, `contents: read`, serialized concurrency |
| FR-003 k6 action + harness unmodified | PASS | diff touches only the new workflow file; `run-seed-load.sh` unchanged |
| FR-004 staging-fixed target, secret-only token, no prod opt-in | PASS | env block inspected; denial path proven in refusal step 3 |
| FR-005 results artifact upload | PASS | `upload-artifact@v4` step with `if-no-files-found: warn` |
| FR-006 README attestation/secret/labeling section | PASS | `scripts/load/README.md` §GitHub Actions generator |
| FR-007 no validator weakening | PASS | deploy/canary/path-policy validators green; oracle floors unchanged (170) |

`[NV]` Remote CI on the PR head and ACR (tríade, collected on the PR); first real dispatch (k6 install proof, caps attestation and token are operator acts — until then any run is bounded-smoke `[NV]` by the harness labeling rule).
