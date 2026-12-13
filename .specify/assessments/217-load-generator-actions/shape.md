# Shape — 217 load generator via GitHub Actions

## Option 1 — Do nothing (keep harness manual-only)
Appetite: small. The venue remains operator-improvised per run; item (3) stays `[NV]`. Rejected: the decision already chose a path; not encoding it wastes it.

## Option 2 — Manual-dispatch workflow wrapping the harness (recommended)
A `workflow_dispatch`-only workflow on `ubuntu-latest` (standard runner, free for public repos) that installs k6 (grafana setup action) and invokes `scripts/load/run-seed-load.sh` unchanged, with rate/duration/max-VUs as dispatch inputs defaulting inside harness caps, target fixed to staging, token from secrets, results JSON uploaded as an artifact. Concurrency group serializes runs (no cancel).
- **Appetite:** small (budget: 1 workflow file + runbook section + refusal-path evidence).
- **Trade-offs:** generator venue is GitHub's network (documented caveat); zero infra and zero cost; every guardrail stays in the harness script as single enforcement point.
- **Rabbit holes:** k6 install action version drift (major-pin consistent with repo action style).
- **What kills it:** if staging ever IP-allowlists egress, runs fail loudly at connection level — surfaced, not silent.

## Option 3 — Self-hosted runner on an operator machine
Appetite: medium. Runner agent maintenance on operator hardware; generator locality better, ops burden worse. Rejected while public standard runners are free.

**Recommended option:** Option 2 — Manual-dispatch workflow wrapping the harness.

## Fora do shape (out of scope of the recommended option)
Scheduled/automatic load; production targeting (denylist stays); threshold/cap changes; runner beyond standard `ubuntu-latest`; token minting automation (operator-issued secret).

## Assumptions to Validate
- A1: `grafana/setup-k6-action` (major-pinned) installs a working k6 on standard ubuntu runners (first dispatch proves or fails loudly).
- A2: Staging host caps attestation by operator (`docker stats`) — until then runs label `[NV]`.
- A3: Staging origin permits Actions egress (no IP allowlist) — first dispatch proves.
