# Decision: concurrent quota proof

- **Slug**: 216-quota-concurrency-proof
- **Decided**: 2026-12-13
- **Verdict**: go
- **Artifacts reviewed**: intake.md ✓ · research.md ✓ · define.md ✓ · concept.md (shape.md) ✓
- **Concept**: .specify/assessments/216-quota-concurrency-proof/shape.md@2026-12-13

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | adequate | Checklist residual is real as a *proof gap*: implementation exists with ordered advisory locks `[EV]`, concurrent claim unproven (no concurrent test in tree). |
| Evidence strength | strong | Mechanism read directly in `file_repository.rs:58-143`; sequential contract + fixture pattern exist to mirror; remaining unknown (NC-1) is exactly what the test executes. |
| Value vs. inaction | adequate | Closes a named Seed-checklist residual with a regression net; cost of inaction is a silently-breakable lock ordering. |
| Feasibility / appetite | strong | One contract mirroring an existing sequential test; floors lockstep is mechanical. |
| Strategic fit | strong | Tenant isolation/quota integrity is core Seed posture (ADR-0005/0006 family). |
| Risk posture | adequate | Test-only unless it fails; if it fails, fix scope is the lock ordering already isolated in one function. |

Lock check: problem adequate ✓ · evidence strong ✓ · Recommended option ≠ none ✓.

## Disposition matrix

| Item | Disposition | V | P | D | I | Justification (1 line) |
|---|---|---|---|---|---|---|
| 1. Concurrent HTTP contract (4×6B vs quota 10, ×3 runs) | ADOPT | A | A | A | A | Directly settles NC-1 on the production path. |
| 2. Floors lockstep files 9→10 (rust.yml + FLOORS) | ADOPT | A | A | M | M | Mechanical gate bookkeeping for the new leg. |
| 3. Checklist corrections (OBJETIVO/ROADMAP item 5 quota part) | ADOPT | A | A | M | A | Records proven state; purge/replay/hub remain open. |
| 4. Repository-only concurrency test instead of HTTP | AVOID | A | A | B | M | Misses staging/orpan interaction on the real path. |
| 5. Close item 5 on faith (no concurrent proof) | REJECT | A | A | B | B | Would certify an unexecuted claim — forbidden by evidence policy. |
| 6. Quota defaults/values retuning | DEFER | M | M | B | B | No demand signal; separate capacity decision. |

Counts: DEFER 1 · AVOID 1 · REJECT 1. Mapping divergence: none (ADOPT items carry the `go`).

## Verdict & Rationale

**go** — specify Option 2 (shape.md). The mechanism is already in place; this cycle adds the missing concurrent proof and corrects the checklist record. If the contract exposes a race, the fix is in-scope per the analyze gate.

## If go — Handoff to `/speckit.specify`

- **Problem**: concurrent aggregate quota is implemented (ordered advisory locks) but unproven under simultaneous uploads; the Seed checklist still lists it as an open residual.
- **Chosen approach**: Option 2 — HTTP-level concurrent contract (4 simultaneous 6-byte uploads vs 10-byte quota, ×3 internal runs), floors lockstep, checklist corrections.
- **In scope**: one contract test in `flora-tests`, floors `files` 9→10 in `rust.yml`+`FLOORS`, OBJETIVO/ROADMAP correction lines, disposable-PG evidence.
- **Out of scope**: quota values, purge↔DB, WS replay, multi-node hub, load testing.
- **Success metrics**: contract green 3× on fresh PG18; gate oracle PASS at 169; persisted bytes ≤ quota with exactly one blob and zero `.tmp` orphans.
- **Carried-forward open questions**: NC-1 answered by execution; purge/replay/hub residuals remain for future cycles.

## Auditoria lexical (§7)

- `Verdict:` present canonical EN ✓ · DEFER/AVOID/REJECT counted 1/1/1 ✓
- Lock: problem adequate ✓ · evidence strong ✓ · Recommended ≠ none ✓
- No criterion rests solely on `[NV]`/`[INF]` ✓ · Concept declared ✓ · Artifacts reviewed complete ✓
- Specify only with R1 at its side (operator trigger + this `Verdict: go`) ✓
