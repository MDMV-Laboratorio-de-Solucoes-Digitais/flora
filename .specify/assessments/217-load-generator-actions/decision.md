# Decision: load generator via GitHub Actions

- **Slug**: 217-load-generator-actions
- **Decided**: 2026-12-13
- **Verdict**: go
- **Artifacts reviewed**: intake.md ✓ · research.md ✓ · define.md ✓ · shape.md ✓
- **Concept**: .specify/assessments/217-load-generator-actions/shape.md@2026-12-13

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | adequate | Item (3) cannot be executed validly today: harness requires off-box generator + attested caps; neither path existed encoded anywhere. |
| Evidence strength | strong | Billing/venue facts from primary vendor docs (GitHub public-repo free standard runners [EV], Oracle/Google free tiers [EV]); harness guardrails read in-tree. |
| Value vs. inaction | adequate | One small workflow converts an indefinitely-[NV] checklist item into a dispatch away (plus operator attestation). |
| Feasibility / appetite | strong | Single workflow file wrapping the existing fail-closed harness; no new infrastructure or secrets beyond the operator's token. |
| Strategic fit | strong | Uses the already-trusted GitHub Actions venue; preserves every deploy/load guardrail; zero-cost aligns with Seed VPS economics. |
| Risk posture | adequate | Manual-only dispatch, harness caps/denylist unchanged, token fingerprint-only; main risks (egress, caps attestation) fail loudly, never silently green. |

Lock check: problem adequate ✓ · evidence strong ✓ · Recommended option ≠ none ✓.

## Disposition matrix

| Item | Disposition | V | P | D | I | Justification (1 line) |
|---|---|---|---|---|---|---|
| 1. Manual-dispatch generator workflow (standard runner) | ADOPT | A | A | A | A | Zero-cost off-box venue using existing harness unchanged. |
| 2. Results artifact upload per run | ADOPT | A | A | M | M | Evidence persistence for the labeled run record. |
| 3. Scheduled/automatic load | AVOID | A | A | B | B | Load generation must stay an explicit operator act. |
| 4. Production target option in workflow | AVOID | A | A | B | B | Harness denylist exists precisely to keep prod opt-in separate. |
| 5. Self-hosted runner on operator machine | DEFER | M | M | B | M | Only if Actions egress ever blocks (A3). |
| 6. Oracle Always Free target now | DEFER | B | M | M | M | Capacity/account friction; revisit if staging caps unattestable. |

Counts: DEFER 2 · AVOID 2 · REJECT 0 (≥8-item rule not triggered; items are the full scope). Mapping: ADOPT items carry the `go`.

## Verdict & Rationale

**go** — specify Option 2. The venue decision was already taken by the SWE (Q6, 2026-12-13); this cycle encodes it as a fail-closed manual workflow around the unmodified harness, with attestation prerequisites documented rather than assumed.

## If go — Handoff to `/speckit.specify`

- **Problem**: no executable zero-cost off-box generator path exists for the spec-210 harness, so Seed item (3) stays `[NV]`.
- **Chosen approach**: manual-dispatch GitHub Actions workflow (standard runner) installing k6 and invoking `run-seed-load.sh` unchanged against staging, token via secret, results as artifact.
- **In scope**: workflow file, runbook/README section (attestation + secret setup + labeling), refusal-path local evidence, validators green.
- **Out of scope**: scheduling, production targeting, threshold/cap changes, caps attestation itself, token minting.
- **Success metrics**: workflow dispatches to a labeled result (0/99) once attested; until then, local refusal paths all exit 2 and validators pass.
- **Carried-forward open questions**: NC-1 caps attestation (operator), NC-2 token secret (operator), A1/A3 first-dispatch proofs.

## Auditoria lexical (§7)

- `Verdict:` present canonical EN ✓ · DEFER/AVOID/REJECT counted 2/2/0 ✓
- Lock: problem adequate ✓ · evidence strong ✓ · Recommended ≠ none ✓
- No criterion rests solely on `[NV]`/`[INF]` ✓ · Concept declared ✓ · Artifacts reviewed complete ✓
- Specify only with R1 at its side (operator trigger + this `Verdict: go`) ✓
