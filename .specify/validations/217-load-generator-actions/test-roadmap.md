# Test roadmap — 217 load generator via GitHub Actions

Scope: FR-001…FR-007. Venue: local shell (harness refusal paths) + offline validators. No load is generated against any real target in this cycle; the first real dispatch is an operator act after caps attestation.

| # | Step | Expected | Automatable |
|---|---|---|---|
| 1 | `bash scripts/load/run-seed-load.sh` (no env) | exit 2, REFUSED opt-in | yes |
| 2 | `ALLOW_LOAD=1 FLORA_LOAD_BASE_URL=https://flora-staging.mdmv.qzz.io` (no token) | exit 2, REFUSED token required | yes |
| 3 | Same + `FLORA_LOAD_BASE_URL=https://flora.mdmv.qzz.io` (production host) | exit 2, REFUSED production denylist | yes |
| 4 | Same as 2 + fake token, k6 absent locally | exit 2, REFUSED k6 not found (after fingerprint line) | yes |
| 5 | YAML parse of `.github/workflows/load-staging.yml` | parses; dispatch-only trigger; no webhook secret names present | yes |
| 6 | `check_deploy_workflows.py` (+self-test), `check_ci_canaries.py --self-test`, `check_ci_path_policy.py`, `check_gate_integrity.py` | all PASS, floors unchanged (170) | yes |

Rollback: delete the workflow file and the README section; the harness itself is untouched.
