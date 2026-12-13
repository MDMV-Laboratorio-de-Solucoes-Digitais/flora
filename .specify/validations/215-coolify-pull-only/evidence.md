# Evidence — 215 Coolify pull-only guarantee (2026-12-13)

Roadmap: `test-roadmap.md`. Venue: local Docker BuildKit on this host (x86_64);
production/staging runners are `linux/arm64`, so absolute times below prove the
cache *mechanism*, not arm64 durations.

| Step | Observed | Result |
|---|---|---|
| 1 deploy validator | `deploy-workflows: PASS` (4 push-automated, branch-guarded, fail-closed) + `--self-test` PASS | PASS |
| 2 gate-proof validator | `gate-proof-self-test: PASS` | PASS |
| 3 gate integrity | PASS (15 legs / 168 floors unchanged) — re-run at PR time if head moves | PASS |
| 4 API cache proof | build 1 cold: 14m48s total, RC 0 (mounts execute and the copy-out-of-mount produces `/app/flora-api-bin`). Build 2 (identical sources): **8.5s**, builder step 12 **CACHED** (layer-cache reuse — the warm-mount-on-changed-sources path is `[NV]` until CI); final image contains `/usr/local/bin/flora-api` (15,391,632 bytes, executable) | PASS |
| 5 web cache proof | build 1: 10m43s RC 0. Build 2: **15s**, step 6 (`npm ci` with cache mount) **CACHED** (layer reuse; warm-mount path `[NV]` until CI); final image contains `docker-entrypoint.sh` and `/app/build/adapter-node.js` | PASS |
| 6 diff audit | 4 workflows (cache params only), 2 Dockerfiles (mounts only), runbook audit table, SDD artifacts — no tag/gate/webhook/secret lines touched | PASS |

Notes:
- The API Dockerfile change is load-bearing in shape: artifacts produced inside a BuildKit cache mount are not committed to image layers, so the binary is copied out of the mount within the same RUN before the final stage copies it. The CACHED second build plus the present binary in the final image prove the pattern end-to-end (docker buildx, `--load`).
- Registry `cache-from/to` (`:buildcache`, `mode=max`) could not be exercised locally without pushing to GHCR (write action on the package namespace); its syntax follows `docker/build-push-action@v6` documented inputs, and the validator confirms no contract pin is violated. First real exercise is the PR's own CI runs. `[NV]` until then.
- NC-3 (live Coolify app source/tag/`force`) remains `[NV]`: the runbook audit table now exists for the operator to fill; no claim is made here about live pull-vs-rebuild.

Proof images were removed after recording (`docker rmi` of the four local tags).
