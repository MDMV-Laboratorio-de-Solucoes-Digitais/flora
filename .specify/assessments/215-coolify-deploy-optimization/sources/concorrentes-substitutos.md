# 215 — Concorrentes/substitutos: alternative deploy topologies

- **Scope:** evidence only — what alternative topologies exist in-repo / in the
  Coolify model as described by in-repo docs, and what each removes from the
  Coolify host. No decision or recommendation.
- **Legend:** `[NV]` = Coolify-side (or live) behaviour not documented in-repo.

## Baseline in-repo evidence (today's documented chain)

**GitHub side [EV, in-repo]:** all four workflows follow the same shape —
checkout `@v4` with `fetch-depth: 0`, gate-proof step, fail-closed webhook
step, GHCR login, `docker/build-push-action@v6` building `linux/arm64` and
pushing, then `POST` to the Coolify webhook with `Authorization: Bearer`
(`.github/workflows/docker-staging.yml:35-76`; same pattern in
`.github/workflows/docker-staging-web.yml:35-77`,
`.github/workflows/docker-frontend.yml:35-77`,
`.github/workflows/docker-production-api.yml:35-76`). Build contexts/tags:
root `Dockerfile` → `flora:staging`/`flora:production` + SHA
(`docker-staging.yml:62-67`, `docker-production-api.yml:62-67`);
`apps/frontend` context → `flora-web:staging`/`flora-web:production` + SHA
(`docker-staging-web.yml:62-68`, `docker-frontend.yml:62-68`). Runners are
`ubuntu-24.04-arm` in all four (e.g. `docker-staging.yml:31`).

**Coolify side as documented in-repo:** the runbook describes the four apps
with Git origins — staging API `dev`, staging web `dev` with
`base_directory=/apps/frontend`, `dockerfile_location=/Dockerfile`,
production API `main`, production web `main`
(`docs/governance/deploy-coolify-cloudflare.md:43-61`); webhook URLs are
`https://coolify.mdmv.qzz.io/api/v1/deploy?uuid=<uuid>&force=false`, one per
app (`deploy-coolify-cloudflare.md:35`). Dated observations: on 2026-12-06
the Coolify deployment queue was slow with "builds Rust no servidor de
30–50 min" (`deploy-coolify-cloudflare.md:143`); on 2026-11-20 the GHCR
image was private (`401` on Coolify pull) and the `Flora Web` app was
reconfigured to build directly from Git
(`docs/governance/2026-11-20-095-frontend-deploy.md:49`).

**Unresolved discrepancy [NV]:** the workflows build+push to GHCR before
the webhook, while the runbook documents Git/Dockerfile app origins; which
side of the webhook the live Coolify apps actually execute (pull prebuilt
image vs rebuild from Git) is not established in-repo — recorded as NC-3 in
`.specify/assessments/215-coolify-deploy-optimization/intake.md:37`. Live
Coolify app configuration is therefore **[NV]** throughout below; only
Coolify behaviour documented in-repo is asserted.

**What the Dockerfiles build (the work in dispute):** API —
`RUN cargo build --release -p flora-api` (root `Dockerfile:5`); web —
`RUN npm ci` + `RUN npm run build` (`apps/frontend/Dockerfile:3-6`).

## Contract constraints any alternative must preserve

Source: `scripts/ci/check_deploy_workflows.py` (docstring `:2-13`).

- **Branch guards/triggers:** `push` only on the workflow's branch plus
  `workflow_dispatch`; `pull_request`/`schedule`/`workflow_run`/
  `repository_dispatch` forbidden; job guard `refs/heads/<branch>`;
  cross-environment ref rejected (`:139-158`). Branch→environment map:
  `dev`→staging, `main`→production (`:33-58`).
- **Gate-proof before webhook:** canonical `check_gate_proof.py` line
  (exact flags incl. `--wait-seconds 1800`), full-history checkout
  (`fetch-depth: 0`), `checks: read`, ordered before the fail-closed step,
  GHCR login, image build and the Coolify webhook (`:69-86`, `:193-205`).
- **Fail-closed webhook:** missing webhook secret fails the job;
  `cancel-in-progress: false`; no `continue-on-error` (`:160-189`).
- **No shared tags/secrets:** one distinct webhook secret per workflow
  (`:167-171`); environment tag present, no `:latest`, no foreign-environment
  tag (`:172-179`); `packages: write` required for GHCR push (`:190-191`).

## (a) Prebuilt GHCR image, pull-only deploy on Coolify

- **What executes on the Coolify host:** container runtime from the
  prebuilt image only — no Dockerfile build steps. In-repo support: the
  workflow names are `GHCR -> Coolify` and the sequence is build/push →
  authenticated webhook "after all checks"
  (`docs/research/2026-11-16-seed-infrastructure-otel-coolify.md:137`);
  prior in-repo research states this shape "tira compilações Rust pesadas
  dos 2 OCPUs" (`docs/research/mdmv-multiagent/infra-observabilidade-flora.md:36`).
  Whether the live apps pull instead of building is **[NV]** (NC-3 above);
  the 2026-11-20 `401` on pull-from-private-GHCR is dated evidence this
  path failed historically for `Flora Web`
  (`2026-11-20-095-frontend-deploy.md:49`).
- **What stays on GitHub runners:** checkout, gate proof, GHCR login,
  `build-push-action` (`linux/arm64`, env+SHA tags, `push: true`) and the
  webhook `POST` (`docker-staging.yml:41-76` and equivalents).
- **Removes from the Coolify host:** the Dockerfile build steps —
  `cargo build --release` (root `Dockerfile:5`) and `npm ci && npm run
  build` (`apps/frontend/Dockerfile:4-6`) — i.e. compilation load; image
  pull replaces it **[NV for live pull behaviour]**.
- **Contract constraints touched:** none if the workflow side is unchanged
  (this is the topology the four workflows already encode); the Coolify app
  side (image source instead of Git source) is outside the checker —
  the checker only sees workflow text (`check_deploy_workflows.py:131-206`).

## (b) Git-based rebuild on Coolify

- **What executes on the Coolify host:** clone of the app's Git branch and
  a Dockerfile build on the host. In-repo evidence: apps documented with
  Git origins and `dockerfile_location` (`deploy-coolify-cloudflare.md:43-61`);
  `Flora Web` reconfigured to "buildar direto do Git" after the GHCR `401`,
  deploy `finished` (`2026-11-20-095-frontend-deploy.md:49`); Rust builds
  observed on the server taking 30–50 min (`deploy-coolify-cloudflare.md:143`).
- **What stays on GitHub runners:** in the documented state, the four
  workflows still run gate proof and (as written) build+push before the
  webhook (`docker-staging.yml:59-76`); whether a Git-rebuild Coolify app
  consumes that pushed image or rebuilds from the webhook alone is **[NV]**.
- **Removes from the Coolify host:** nothing re build load — compilation
  (`Dockerfile:5`, `apps/frontend/Dockerfile:4-6`) runs on the host; it
  removes instead the GHCR pull dependency that failed with `401`
  (`2026-11-20-095-frontend-deploy.md:49`).
- **Contract constraints touched:** a workflow that stopped building/pushing
  would collide with the checker as written: `packages: write` required
  (`:190-191`), environment+SHA tags required / `:latest` forbidden
  (`:172-179`), gate proof ordered before GHCR login and image build
  (`:81-86`, `:201-205`). Branch alignment becomes a Coolify-side property
  (app branch `dev`/`main`, `deploy-coolify-cloudflare.md:43-61`) that the
  checker cannot see — **[NV]**.

## (c) Build cache mount / registry cache

- **What executes on the Coolify host:** the same build as (a) or (b),
  wherever it runs, with layer/dependency reuse instead of cold rebuild.
  In-repo evidence of absence: none of the four deploy workflows passes
  `cache-from`/`cache-to` to `build-push-action`
  (blocks at `docker-staging.yml:59-67` and equivalents), and neither
  Dockerfile uses a cache mount (root `Dockerfile:1-11`,
  `apps/frontend/Dockerfile:1-17`). Cache usage elsewhere in-repo is CI-only
  and unrelated to image builds (`actions/cache@v4` for Bun/Playwright in
  `.github/workflows/ci.yml:37-42`, `:57-63`).
- **What stays on GitHub runners:** if the build stays on runners (a),
  cache-from/to on `build-push-action` is a runner-side change; if the
  build is on Coolify (b), cache behaviour is Coolify-side — **[NV]**, not
  documented in-repo.
- **Removes from the Coolify host:** only the repeated fraction of build
  work (unchanged layers / re-downloaded dependencies); the build itself
  still executes where it executed. Magnitude on this workload is **[NV]**
  (no measurement in-repo).
- **Contract constraints touched:** `validate_text` enumerates branch,
  guard, webhook, tag, concurrency and gate-proof rules
  (`check_deploy_workflows.py:131-206`) and contains no cache rule, so
  adding cache parameters to the build step does not by itself violate a
  listed constraint; Dockerfile cache-mount edits are outside checker scope.

## (d) Separate build server / remote builder

- **What executes on the Coolify host:** runtime only, with compilation
  elsewhere. In-repo support is directional only: prior research records
  "builds pesados devem ficar fora do Gru" and builds on the same machine
  can lock the server (`infra-observabilidade-flora.md:34`, `:67`, `:94`).
  No in-repo configuration of a second Coolify server or remote builder
  exists; Coolify multi-server/remote-builder mechanics are **[NV]**
  (not documented in-repo).
- **What stays on GitHub runners:** two sub-shapes, both [NV] live:
  build on runners + runtime on a separate server (identical workflow side
  to (a), `docker-staging.yml:31`, `:59-76`), or build on the separate
  server triggered by the same webhook.
- **Removes from the Coolify host:** compilation and its queue contention —
  the 30–50 min Rust builds observed on-server
  (`deploy-coolify-cloudflare.md:143`) move off the runtime host.
- **Contract constraints touched:** trigger-path rules unchanged (branch
  guards, distinct webhooks, fail-closed, gate-proof-before-webhook —
  `check_deploy_workflows.py:139-205`); if the GH `build-push-action` step
  were removed, the `packages: write` and tag rules (`:172-179`, `:190-191`)
  are the ones that would change meaning. Server placement itself is
  outside the checker — **[NV]**.

## (e) Do-nothing (current in-repo topology retained)

- **What executes on the Coolify host:** whatever the live apps are
  configured to do on the webhook — **[NV]** (pull vs rebuild, NC-3).
  Dated in-repo observation: Rust builds on-server of 30–50 min and a slow
  deployment queue (`deploy-coolify-cloudflare.md:143`).
- **What stays on GitHub runners:** exactly the current four workflows —
  gate proof (`--wait-seconds 1800`), fail-closed step, GHCR login,
  `linux/arm64` build+push with env+SHA tags, webhook `POST`
  (`docker-staging.yml:41-76`; equivalents cited in Baseline).
- **Removes from the Coolify host:** nothing.
- **Contract constraints touched:** none; this is the state the checker
  currently enforces (`check_deploy_workflows.py:2-13`, `:350-351`).
