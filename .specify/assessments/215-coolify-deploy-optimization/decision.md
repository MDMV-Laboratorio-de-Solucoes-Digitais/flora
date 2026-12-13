# Decision: Coolify deploy overload — pull-only guarantee

- **Slug**: 215-coolify-deploy-optimization
- **Decided**: 2026-12-13
- **Verdict**: go
- **Artifacts reviewed**: intake.md ✓ · research.md ✓ · problem.md ✓ · concept.md ✓
- **Concept**: .specify/assessments/215-coolify-deploy-optimization/concept.md@2026-12-13

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | adequate | Operator report + dated runbook records of 30–50 min on-server Rust builds and a slow queue (2026-12-06); no host telemetry signature yet (NC-2 remainder) caps it below strong. |
| Evidence strength | adequate | Workflow side is fully evidenced in-repo and live run history is sampled via `gh` (C1–C6, `[EV]`); the live Coolify mechanism is `[NV]` (NC-3) but the recommended concept's first step is the audit either way, so the decision does not rest on the unknown. |
| Value vs. inaction | adequate | Duplicate cold builds (GitHub + possibly host) on every merge plus queueing on a small host; inaction keeps paying it ~63 staging times/day in the sampled window. |
| Feasibility / appetite | adequate | Option 2 reuses the existing GHCR pipeline and needs operator-side app config plus cache parameters; no new infrastructure, validator-compatible. |
| Strategic fit | strong | Directly serves the Seed VPS test (ADR-0001): heavy compilation off the 2 vCPU-class runtime host is the profile's founding constraint. |
| Risk posture | adequate | Contract properties preserved by construction; main risk (GHCR pull auth, the 2026-11-20 precedent) is named, auditable first, and rollback is the documented git-source configuration. |

Lock check (§5): problem validity adequate ✓ · evidence strength adequate ✓ · `Recommended option: Option 2 ≠ none` ✓. No criterion rests solely on `[NV]`/`[INF]`; NC-3 is carried as a specify validation (A1), never as support.

## Disposition matrix

| Item | Disposition | V | P | D | I | Justification (1 line) |
|---|---|---|---|---|---|---|
| 1. Audit live Coolify config (source/tag/force × 4 apps) | ADOPT | A | A | A | A | Cheapest step; resolves NC-3 and decides every branch below. |
| 2. Enforce pull-only GHCR deploy on any Git-sourced app | ADOPT | A | M | A | A | Removes compilation from the runtime host using the existing pipeline. |
| 3. Fix GHCR pull credentials/visibility on the host | ADOPT | M | M | A | A | The 2026-11-20 `401` is the known failure this must pre-empt. |
| 4. Registry layer cache (`cache-from/to`) on GitHub builds | ADOPT | A | A | M | M | One-line-class workflow change; only speeds the remaining build. |
| 5. BuildKit cache mounts (cargo/npm) in Dockerfiles | ADAPT | A | M | M | M | Adopt only if post-audit builds still dominate wall time. |
| 6. Separate builder host / remote builder | DEFER | B | M | M | M | Capacity/ops cost unjustified until pull-only is proven insufficient. |
| 7. Off-peak scheduling / deploy coalescing | DEFER | M | M | B | B | Treats queue symptom; revisit only with post-O2 measurements. |
| 8. `cancel-in-progress: true` to clear the queue | AVOID | A | A | B | B | Breaks the fail-closed queue contract the validator enforces. |
| 9. `:latest` tags to simplify pull/rollback | AVOID | A | A | B | B | Validator-rejected; collides staging/production `flora` images. |
| 10. Skip/shorten gate proof for deploy speed | AVOID | A | A | B | B | Destroys the same-SHA proof property; rejected by pin mutations. |
| 11. Do nothing (no audit, no measurement) | REJECT | A | A | B | B | Leaves dated 30–50 min on-server builds unexamined indefinitely. |

Counts: DEFER 2 · AVOID 3 · REJECT 1 (≥8 items with rejections present — no rubber stamp). Mapping note: items 6–7 DEFER diverge from the global `go` because they are explicitly conditional on the audit outcome (A1); every ADOPT/ADAPT item is inside the recommended option.

## Verdict & Rationale

**go** — specify Option 2. The problem is evidenced beyond anecdote (dated on-server build records, quantified deploy cadence, zero cache in the path), the mechanism unknown (NC-3) is resolved by the option's own first step, and the fix uses machinery the workflows already publish while preserving the deploy security contract byte-for-byte in spirit. Inaction keeps paying duplicate cold builds and queue contention on the smallest host in the system.

## If go — Handoff to `/speckit.specify`

- **Problem**: Flora deploys saturate the Coolify server; dated records show 30–50 min Rust builds executing on the host itself while CI also builds and pushes the same images from GitHub runners on every merge.
- **Chosen approach**: Option 2 — Pull-only guarantee (audit live app config → enforce GHCR image source with working pull credentials → registry cache on the GitHub-side builds), preserving the validated deploy contract.
- **In scope**: per-app source/tag/`force` audit (operator exports), GHCR pull credential/visibility fix, Coolify app source reconfiguration where Git-based, `cache-from/to` on the four build steps, before/after deploy measurement (wall time + host build absence in Coolify logs).
- **Out of scope**: separate builder host (deferred trigger), provider/host migration, runtime tuning, deploy-frequency policy, any weakening of gate-proof/webhook/tag/fail-closed rules.
- **Success metrics**: zero `docker build` steps in Coolify deployment logs for Flora apps; median GitHub-side image build reduced via cache; `check_deploy_workflows.py` PASS with no property weakened.
- **Carried-forward open questions**: NC-3 (live config — specify task zero), NC-1 (host spec; separate-builder trigger), NC-2 remainder (host CPU/RAM signature, instrument before/after), buildx `unknown blob` root cause (`[NV]`, non-load-bearing).

## Auditoria lexical (§7, self-check before signing)

- `Verdict:` present and canonical EN ✓ · DEFER/AVOID/REJECT counted: 2/3/1 ✓
- Lock: problem adequate ✓ · evidence adequate ✓ · Recommended option ≠ none ✓
- No `[NV]`/`[INF]` sustains `strong`; no criterion rests solely on them ✓ · Concept declared ✓ · Artifacts reviewed complete ✓
- Specify mentioned only with R1 at its side: execution requires operator trigger + this `Verdict: go` ✓
