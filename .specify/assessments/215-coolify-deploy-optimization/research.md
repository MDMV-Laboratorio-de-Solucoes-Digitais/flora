# Research — 215 Coolify deploy optimization

**Evidence confidence (overall): medium**

Decisional question: what evidence separates `go` from `kill`/`needs-clarification`? Whether Flora builds run on GitHub runners, on the Coolify host, or both — and whether that mechanism is certain enough to shape an optimization.

## Layer by axis (question · owner · NC destination · seals)

| Axis | Owner | NCs | Destination |
|---|---|---|---|
| `capacidades-reais` | subagent → `sources/capacidades-reais.md` | NC-3 | Live Coolify source config stays `[NV]`; workflow side fully evidenced |
| `fit-local-restricoes` | subagent → `sources/fit-local-restricoes.md` | NC-1, NC-2 | Host spec `[NV]` (non-load-bearing for the decision); no cache anywhere in the Docker path `[EV]` |
| `manutencao-e-saude` | subagent → `sources/manutencao-e-saude.md` | NC-2 | Frequency/durations/failures measured via `gh` 2026-12-13; host resource signature stays `[NV]` |
| `concorrentes-substitutos` | subagent → `sources/concorrentes-substitutos.md` | NC-3 | Alternatives enumerated with contract impact; live pull-vs-rebuild `[NV]` |
| `adversarial-seguranca` | subagent → `sources/adversarial-seguranca.md` | — | Security contract fully mapped with file:line; preservation list for any optimization |

Seals used: `[EV]` verified in accessed source (repo files / `gh` API), `[NV]` not verified (live Coolify config), `[INF]` synthesis inference. No mirror/MT sources were relied on.

## Claims register (load-bearing only)

| ID | Claim | Seal | Disposition |
|---|---|---|---|
| C1 | The four versioned deploy workflows build `linux/arm64` on GitHub `ubuntu-24.04-arm` runners and push GHCR (env + SHA tags) **before** any webhook, after same-SHA/tree gate proof | `[EV]` high (`docker-*.yml:31-76` ×4) | carried |
| C2 | The webhook POST carries no body, image or SHA — what Coolify does next is decided by app configuration outside the repo | `[EV]` high (`docker-staging.yml:74-76`) | carried |
| C3 | Dated runbook records: apps configured with Git origins (2026-11-23) and "builds Rust no servidor de 30–50 min" with a slow deployment queue (2026-12-06); a GHCR `401` once forced `Flora Web` to build directly from Git (2026-11-20) | `[EV]` dated records, medium | carried — suggests live apps may rebuild on-host today |
| C4 | Deploy frequency/duration (sampled 2026-12-13, 50 runs/workflow): staging ≈31.5 runs/day/workflow (median wall 9:00 API / 7:32 web), production ≈8.9/day (5:28 / 4:10); 195/200 success; failures: gate-proof 2, buildx `unknown blob` 2, webhook timeout 1 | `[EV]` high for the sample | carried |
| C5 | No build cache exists in the Docker path: no `cache-from/to`, no BuildKit cache mounts, no sccache; `.dockerignore` even excludes `Cargo.lock`; every image build is cold on whichever side executes it | `[EV]` high | carried |
| C6 | The deploy security contract (branch guards, distinct webhooks, env+SHA tags, no `:latest`, gate-proof before publish, fail-closed, `cancel-in-progress: false`) is enforced by `check_deploy_workflows.py` + `check_gate_proof.py` | `[EV]` high (validators PASS offline) | carried — optimization constraint |
| C7 | Live Coolify apps pull the GHCR image instead of rebuilding from Git | `[NV]` (NC-3) | **load-bearing unknown** — first specify step must audit it; the recommended concept works in both worlds (see concept.md) |

NC destinations: NC-1 (host spec) → `[NV]` non-load-bearing (named risk: if the host is far below
the Seed target, pull-only may not suffice and the deferred separate-builder option activates).
NC-2 (overload signature) → partially answered by C4 `[EV]`; host CPU/RAM signature stays `[NV]`
non-load-bearing (specify instruments before/after). NC-3 (live Coolify config) → `[NV]` carried
into specify as task zero; it does not block `go` because the recommended option's first move is
the audit either way, and every branch of the audit leads to a defined configuration.

## Users & Demand

- Operator (SWE) observes server overload during Flora deploys (intake, `[NEEDS CLARIFICATION: NC-2]` for the exact signature). [source: intake]
- Demand is operational, not aspirational: every push to `dev` fans out to two deploy workflows and every push to `main` to two more (C4; paired timestamps in the sample), so deploy load scales with merge frequency — currently ~63 staging workflow runs/day in the sampled window (API+web). [source: manutencao-e-saude]
- Confidence: **medium** (operator report + dated runbook records; no host telemetry — NC-1/NC-2).

## Prior Art

- In-repo prior research already concluded heavy Rust compiles should stay off the small host via GitHub Actions + GHCR (`docs/research/mdmv-multiagent/infra-observabilidade-flora.md:36`, INF-10; `docs/research/2026-11-16-seed-infrastructure-otel-coolify.md:137`). [EV]
- The incident history shows the pull path was tried and abandoned for `Flora Web` after a GHCR `401` (2026-11-20), falling back to on-host Git builds — the likely origin of today's server load. [EV dated]
- Coolify's own documented minimum is 2 CPU/2 GB (research INF-08 in-repo); an issue record cites 40–45% of one core with 90–100% peaks on 2 vCPU/4 GB for Coolify itself, before any app build. [EV-mirror via in-repo research — counts as one source, not two]

## Market & Context

- Internal platform context only: this is self-hosted production/staging for one product; there is no vendor market choice in scope. The relevant external constraint is the Seed profile itself (2 vCPU/4 GB target host class, `docker-compose.yml` runtime caps 1 g/1 CPU-class services; builder limits are declared nowhere). [EV]
- Cost of inaction is already visible: a dated slow Coolify deployment queue with 30–50 min on-server Rust builds (2026-12-06), plus buildx `unknown blob` failures and a webhook timeout in the current sample (C4). [EV]

## Data & Constraints

- Build weight (from-scratch): 433-crate Rust graph, release profile `opt-level=3`/`lto=thin`/`codegen-units=1`; frontend `npm ci` (318 packages) + `vite build`; no layer-split dependency stage in the API Dockerfile and no cache anywhere (C5). [EV]
- Constitutional/contract constraints any optimization must preserve (C6): branch→environment binding, distinct webhook secret per app, env+SHA tags (never `:latest`), gate-proof strictly before publish/webhook, fail-closed webhook, `cancel-in-progress: false`. The deploy-contract validator runs inside the required `rust-build` job, so contract breaks also block the merge proof. [EV]
- Known validator blind spots (adversarial axis): `deploy` dispatch default, `COOLIFY_API_TOKEN` presence, `curl --fail`/platform/runner strings, and permissions beyond `checks: read`+`packages: write` are present in YAML but not pinned; GitHub `environment:` keys are absent. [EV]

## Evidence Against the Idea

- The versioned workflows **already** build on GitHub runners and push to GHCR (C1) — if the live Coolify apps are in fact pull-only, the "builds overload the server" premise is wrong and the overload must come from elsewhere (pull/restart churn, queueing of ~63 staging deploys/day, runtime co-residents). NC-3 decides this; the runbook's dated Git-origin records (C3) make on-host rebuilds the likelier current state, but likelihood is not proof. [INF from C1+C3]
- Even under pull-only, C4 shows the GitHub-side build itself is cold every push (C5): shortening it with registry cache helps CI time but does nothing for host load. An optimization aimed only at build speed would miss the reported symptom.
- Deploy success is currently high (195/200 sampled): the problem is host load/queueing, not deploy correctness — an optimization that trades correctness (gate proof, fail-closed) for speed would be a regression (C6). [EV]

## Gaps & Open Questions

- NC-3 (live Coolify app source/tag/`force` semantics per app) — `[NV]`, load-bearing for mechanism, resolved as specify task zero (audit with operator-visible config exports).
- NC-1 (host specification/co-residents) — `[NV]`, non-load-bearing; becomes the separate-builder trigger if pull-only proves insufficient.
- NC-2 (host resource signature during deploys) — partially `[EV]` via `gh` (frequency/durations/failures); CPU/RAM signature `[NV]`, to be instrumented before/after in specify.
- Root cause of the two buildx `unknown blob` failures — `[NV]`, not load-bearing for this decision.

## Sources

- `sources/capacidades-reais.md` — workflow/runbook evidence map (C1, C2, C6 partial).
- `sources/fit-local-restricoes.md` — build weight, cache inventory, runtime caps (C5).
- `sources/manutencao-e-saude.md` — `gh run list` sample 2026-12-13T01:49:50Z, 200 runs (C4).
- `sources/concorrentes-substitutos.md` — five topologies vs contract constraints (C7 context).
- `sources/adversarial-seguranca.md` — enforced properties + naive-optimization weakening table (C6).
- In-repo primary docs cited inside the axes: `docs/governance/deploy-coolify-cloudflare.md`, `docs/governance/2026-11-20-095-frontend-deploy.md`, `scripts/ci/check_deploy_workflows.py`, `scripts/ci/check_gate_proof.py`.

Provisional dispositions per item are recorded in `decision.md` (matrix); nothing above re-decides them.
