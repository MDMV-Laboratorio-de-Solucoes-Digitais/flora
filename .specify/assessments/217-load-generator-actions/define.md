# Define — 217 load generator via GitHub Actions

## Inputs used
intake.md · research.md · SWE decision Q6 (Actions generator + staging target, R$0)

## Problem statement
The spec-210 load harness exists and is fail-closed, but there is no executable off-box generator path at zero cost: running k6 on the target host or on this shared dev machine invalidates the measurement, so item (3) of the Seed checklist stays `[NV]` for lack of a runnable, valid venue — not for lack of a harness.

## Affected users & stakeholders
- SWE/operator: needs a repeatable, zero-cost way to execute the attested load run.
- Future maintainers: need the venue encoded once (workflow + runbook) instead of re-deriving it per run.

## Goals
- A manual-only GitHub Actions workflow runs the unmodified harness from a standard runner (free on this public repo), targeting staging by default.
- All harness guardrails (opt-in, caps, prod denylist, token fingerprint) remain the single enforcement point.
- The runbook states the attestation prerequisites (caps via `docker stats`, org-scoped token secret) and the labeling rule.

## Non-Goals
- Scheduling/automatic load (manual dispatch only, ever).
- Loading production (harness denylist stays; `ALLOW_PROD_LOAD` is never set by the workflow).
- Changing harness thresholds, caps logic, or the k6 script.
- Attesting caps or minting tokens (operator acts; workflow fails closed without them).

## Success metrics
- Workflow file parses, validators green (`check_deploy_workflows` unaffected — new file carries no webhook secrets; path-policy/canaries unaffected).
- Local refusal-path evidence: harness exits 2 without opt-in/token/k6 (unchanged behavior).
- First real run after operator attestation: exit 0 (thresholds pass) or 99 (violation) with results artifact uploaded — labeled `[EV]` only with caps attestation recorded.

## Cost of inaction
Item (3) remains `[NV]` indefinitely; each future attempt re-derives the venue from scratch.

## Constraints
- Manual dispatch only; standard runner only (larger runners are billed even on public repos).
- Token only via repository secret; never in workflow inputs/logs (harness prints fingerprint prefix only).
- New workflow must not trip deploy-contract validators (no webhook secret names anywhere in the file).

## "Done" looks like
An operator with an attested staging host and a stored token can dispatch the workflow and get a labeled result (exit 0/99 + JSON artifact) with zero new infrastructure spend.
