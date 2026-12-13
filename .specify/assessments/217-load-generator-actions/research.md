# Research — 217 load generator via GitHub Actions

**Evidence confidence (overall): high**

Decisional question: which zero-cost path yields a *valid* (labelable `[EV]`) spec-210 run? Criterion: off-box generator + caps-attested target, both satisfiable without spend.

## Layer (single axis, orchestrator-executed against primary sources)

- `caminhos-r$0` — GitHub billing docs, Oracle Always Free docs, Google free-tier docs, repo visibility, harness guards. NC destinations below.

## Findings

- **[EV]** This repo is **PUBLIC** (`gh repo view`); GitHub's billing docs state standard GitHub-hosted runners are free in public repositories (only *larger* runners are billed there): https://docs.github.com/en/billing/managing-billing-for-your-products/managing-billing-for-github-actions/about-billing-for-github-actions
- **[EV]** The harness (`scripts/load/run-seed-load.sh`) already enforces every precondition except host-class attestation: `ALLOW_LOAD=1` opt-in, explicit target, production-host denylist, numeric caps (rate ≤50/s, ≤300s, ≤100 VUs), token presence (fingerprint only), k6 required on the generator host. Refusals exit 2 before k6 runs.
- **[EV]** Oracle Always Free offers 2 OCPU ARM + 12 GB for life (docs.oracle.com Always Free Resources) — viable target, but needs account creation (home-region lock-in, capacity lottery, idle reclamation).
- **[EV]** Google free tier is 1× e2-micro in US regions with a billing account — too weak as a Seed-class target; fine as a generator but dominated by the Actions option.
- **[EV]** The staging apps are publicly reachable (probes 200 today), so an Actions-hosted generator can reach the target without tunnels or new infra.

## NC destinations

- NC-1 (staging caps attestation): carried to execution time — the workflow runbook section states the `docker stats` check the operator must perform; until attested, runs are labeled bounded-smoke `[NV]` per the harness labeling rule. Non-blocking for building the workflow.
- NC-2 (token secret): operator act (mint org-scoped token, store as repo secret `FLORA_LOAD_TOKEN`); workflow fails closed (exit 2) without it, by harness design.

## Evidence Against the Idea

- A GitHub-hosted generator measures from GitHub's network, not from a user's network — latency/throughput characteristics differ from a local generator; thresholds in spec 210 are server-side (p95/p99 of `/health/ready` + workspaces), so generator location affects client-side saturation (VU memory) more than measured server latency. Accepted and documented in the runbook section.
- Runner egress IPs are shared/dynamic — if staging ever IP-allowlists, this path breaks loudly (connection failures), not silently.

## Sources
- GitHub Docs — Actions billing (above, consulted 2026-12-13).
- Oracle Docs — Always Free Resources (compute shapes, idle reclamation).
- Google Cloud Docs — Free features (e2-micro limits).
- `scripts/load/run-seed-load.sh`, `scripts/load/README.md`, `gh repo view` (visibility PUBLIC).
