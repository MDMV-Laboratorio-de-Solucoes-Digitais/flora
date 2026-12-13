# Evidence — 217 load generator via GitHub Actions (2026-12-13)

Roadmap: `test-roadmap.md`. Venue: local shell + offline validators. No load was
generated against any real target in this cycle.

| Step | Observed | Result |
|---|---|---|
| 1 refusal: no opt-in | `REFUSED: ALLOW_LOAD=1 is required…`, rc=2 | PASS |
| 2 refusal: no token | `REFUSED: FLORA_LOAD_TOKEN is required…`, rc=2 | PASS |
| 3 refusal: production target | `REFUSED: target looks like production… ALLOW_PROD_LOAD=1 only with SWE approval`, rc=2 | PASS |
| 4 refusal: no k6 locally | fingerprint line printed (`token=sha256:3f4a49ed8db2…`, fake token not echoed), then `REFUSED: k6 not found in PATH…`, rc=2 | PASS |
| 5 YAML + workflow shape | parses (PyYAML); `workflow_dispatch`-only triggers, standard runner, timeout 15m, `contents: read`, serialized concurrency | PASS |
| 6 validators | `deploy-workflows: PASS` + `--self-test` PASS; `ci-path-policy: PASS (10 checks)`; canaries self-test mutations detected; gate oracle re-run at PR time | PASS |

`[NV]` First real dispatch result (exit 0 vs 99), k6 install on the runner via
`grafana/setup-k6-action@v1`, staging caps attestation, and token secret provisioning
(operator acts, per spec 217 FR-001/FR-006). Until attested, any dispatch outcome is
bounded-smoke evidence only, per the harness labeling rule.
