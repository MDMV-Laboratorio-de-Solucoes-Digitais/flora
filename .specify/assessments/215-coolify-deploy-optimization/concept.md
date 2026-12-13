# Concept — 215 Coolify deploy optimization

Options are stated as observable behavior (what executes where), not as file/CLI/API designs. Appetite is a budget, not an estimate.

## Option 1 — Instrument only ("measure first, change nothing")
During the next deploys, record on the Coolify host what actually executes per deployment (build vs pull, duration, CPU/RAM peaks) and keep the current topology untouched.
- **Appetite:** small
- **Trade-offs:** cheapest evidence; resolves NC-1/NC-2/NC-3 empirically. But if on-host rebuilds are confirmed, the overload continues unchanged while measuring, and the duplicate GitHub+host build cost keeps being paid on every merge.
- **Rabbit holes:** host telemetry tooling on a production box; attributing load when builds overlap.
- **What kills it:** as a standalone response it leaves a dated, recorded 30–50 min on-server build in place.

## Option 2 — Pull-only guarantee (recommended)
Guarantee that on every Coolify deploy the host only pulls and runs the prebuilt GHCR image: first audit each live app's source/tag/`force` configuration, fix any Git-sourced app to the GHCR image the workflows already publish (including solving the GHCR pull credential that caused the 2026-11-20 fallback), and add registry layer caching to the GitHub-side builds so the single remaining build is fast. The four workflows' contract (gate-proof order, distinct webhooks, env+SHA tags, fail-closed) stays exactly as validated today.
- **Observable behavior:** after a merge, the GitHub workflow compiles once (warm cache) and pushes; the Coolify deployment log shows pull+run with zero `docker build` steps on the host, for staging and production apps alike.
- **Appetite:** medium — one operator-side configuration audit/fix across four apps (the unknown, NC-3), pull-credential provisioning, and cache parameters in existing workflow steps. No new infrastructure.
- **Trade-offs:** removes compilation from the runtime host entirely (the reported bottleneck) using machinery the workflows already publish; depends on the GHCR pull path working from the host (the historical 401 is the known failure to pre-empt in the audit). If the audit shows apps are already pull-only, this option collapses to the cache + instrumentation subset and the remaining load is re-diagnosed from measurement.
- **Rabbit holes:** Coolify `force` semantics and tag mutability (does the app follow the updated `:staging` digest on webhook?); GHCR package visibility defaults for new packages.
- **What kills it:** if GHCR pulls from the host cannot be made reliable, or if measurement shows compilation was never on the host and the load is runtime/pull churn — then the deferred builder/frequency options take over.

## Option 3 — Separate builder host
Move compilation to a dedicated build machine/remote builder so neither the GitHub runners' cost model nor the runtime host changes topology otherwise.
- **Appetite:** large (new host, credentials, Coolify multi-server mechanics `[NV]`).
- **Trade-offs:** removes compilation from the runtime host without depending on GHCR pull behavior, but adds a second machine to operate for a problem the existing pipeline may already solve; overkill if Option 2's audit confirms pull-only is one config flip away.
- **Rabbit holes:** Coolify remote-builder support on the installed version; credential distribution to a new host.
- **What kills it:** cost/operations appetite — deferred unless Option 2's audit proves pull-only insufficient.

## Comparison (one line each)
- O1 removes nothing; it only measures. O2 removes host compilation with existing machinery. O3 removes host compilation with new machinery.

**Recommended option:** Option 2 — Pull-only guarantee.

## Fora do shape (out of scope of the recommended option)
- Separate builder host / second server (Option 3, deferred trigger named above).
- Coolify replacement or provider migration; runtime autoscaling/tuning unrelated to deploys.
- Deploy-frequency policy (batching/scheduling merges) — deferred; revisit only if measurement after O2 still shows queue saturation.
- Any weakening of gate-proof, webhook separation, tag, or fail-closed rules (contract must stay green as-is).

## Assumptions to Validate
- A1 (NC-3): each live app's source is auditable via operator exports, and at least the dated Git-origin records are either still true (→ reconfigure to image) or already superseded by pull-only (→ collapse to cache+measure).
- A2: GHCR pulls succeed from the Coolify host once visibility/credentials are set (the 2026-11-20 `401` is reproducible-diagnosable, not a platform impossibility).
- A3: Coolify redeploys on webhook actually fetch the just-pushed env-tagged digest (tag mutability + `force` semantics on the installed version) — verified in the audit canary deploy.
- A4: Registry layer cache measurably shortens the GitHub-side cold build on this workload (no in-repo measurement exists yet).
