# Test roadmap — 215 Coolify pull-only guarantee

Scope: FR-001…FR-006. Venue: local Docker BuildKit (host x86_64) + offline validators. No Coolify/GitHub environment is modified by this roadmap; the live-config audit (FR-001) is an operator step recorded in the runbook.

| # | Step | Expected | Automatable |
|---|---|---|---|
| 1 | `python3 scripts/ci/check_deploy_workflows.py` + `--self-test` | PASS (4 workflows, no contract rule weakened) | yes |
| 2 | `python3 scripts/ci/check_gate_proof.py --self-test` | PASS | yes |
| 3 | `python3 scripts/ci/check_gate_integrity.py` | PASS (floors unchanged, 15/168) | yes |
| 4 | API image: two consecutive `docker buildx build --load` | build 1 cold succeeds; build 2 shows the cargo step `CACHED`, total in seconds; `flora-api` binary present in final image | yes |
| 5 | Web image: two consecutive builds from `apps/frontend` | build 2 shows `npm ci` `CACHED`; `build/` present in final image | yes |
| 6 | Diff audit vs `github/dev` | only the 4 deploy workflows (cache params), 2 Dockerfiles (mounts), runbook, SDD artifacts | yes |

Rollback: drop the `cache-from/to` lines and mounts (previous Dockerfiles/workflows verbatim); no data or config migration involved.
