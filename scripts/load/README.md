# Seed load harness (spec 210)

Executable form of the approved design in
[`docs/research/2026-11-16-031-load-restore-feasibility.md`](../../docs/research/2026-11-16-031-load-restore-feasibility.md)
(§5.6 corrected k6 script, §7 thresholds A1/A2). This harness is **not** a CI
gate and never runs unattended: the runner refuses to generate load unless
its machine-checkable preconditions are satisfied; the host-class and
off-box-generator conditions below are operator-attested (see the labeling
rule — the runner cannot verify them in code).

## What this is

- `k6-flora-load.js` — open-loop `constant-arrival-rate` scenario over
  `/health/ready` and `/api/v1/workspaces` (org-scoped bearer token via env).
  Thresholds (031 A1/A2/A3): `p(95)<300ms`, `p(99)<1000ms`, failures `<1%`,
  checks `100%`, achieved rate `>= 90%` of target (2 requests/iteration),
  zero dropped iterations. k6 exits `99` on threshold violation, `0` on pass.
  The VU pool is fully pre-allocated within the operator's `MAX_VUS` cap
  (`preAllocatedVUs: MAX_VUS`): pre-allocating only a few VUs made on-demand
  scale-up drop the first scheduled iteration at startup (run 49282216411 —
  exit `99` with checks 300/300 and p95 200ms). Arrival rate and thresholds
  are unchanged, and a genuinely starved cap still fails `dropped_iterations`.
- `run-seed-load.sh` — fail-closed wrapper: requires `ALLOW_LOAD=1`, an
  explicit target, refuses the production hosts (`flora.mdmv.qzz.io`,
  `flora-api.mdmv.qzz.io`) unless `ALLOW_PROD_LOAD=1` is also set, enforces
  caps (`RATE ≤ 50/s`, `DURATION_SECS ≤ 300`, `MAX_VUS ≤ 100`), requires the
  token via env (prints only a sha256 fingerprint), requires `k6` and
  `curl` on PATH (curl serves the preflight),
  preflights the token with one authenticated `GET /api/v1/workspaces`
  (non-200 → exit `2` before k6 runs, no load generated), and writes results
  to `scripts/load/results/k6-<timestamp>-<pid>.json`
  (gitignored; override with `FLORA_LOAD_RESULTS_DIR`). All refusals exit
  `2` before k6 runs. The k6 exit code is propagated (`99` = threshold
  violation).

## Preconditions (all mandatory for a valid run)

1. **Real Seed-class target**: a 2 vCPU / 4 GB host (or cgroup-capped
   equivalent) running the compose profiles, with caps actually enforced
   (verify with `docker stats` / cgroup `memory.max` — if limits show
   `max`/unlimited, stop: the drill is meaningless, per 031 §5.2).
2. **Off-box generator**: k6 installed on a *different* machine
   (`go install go.k6.io/k6@latest` or a release binary on the generator
   host — never on the target). Running the generator on the target shifts
   the measurement and invalidates the run (031 §5/§7).
3. **Org-scoped token**: mint following `docs/dev-smoke.md` (password login →
   `select-organization`, or the `dev-mint` session minter + select), keep it
   only in `FLORA_LOAD_TOKEN`, never echo it (the runner prints just a
   fingerprint). The token's session must already be organization-scoped;
   the script sends no `X-Organization-ID` header (org comes from the
   verified session). Sessions expire: an expired token now fails the
   wrapper's preflight immediately (exit `2`, no load generated) instead of
   surfacing mid-run as check failures (observed 2026-12-14, run 49322147011).

## Run

```bash
ALLOW_LOAD=1 \
FLORA_LOAD_BASE_URL="http://<target>:33000" \
FLORA_LOAD_TOKEN="$FLORA_LOAD_TOKEN" \
FLORA_LOAD_RATE=5 \
FLORA_LOAD_DURATION_SECS=30 \
scripts/load/run-seed-load.sh
echo "exit=$?"   # 0 = thresholds passed, 99 = threshold violation, 2 = refused
```

## GitHub Actions generator (spec 217)

`.github/workflows/load-staging.yml` encodes the off-box generator venue:
manual dispatch only, standard `ubuntu-latest` runner (free for public repos),
k6 installed by `grafana/setup-k6-action@v1`, and this same harness invoked
unmodified against staging (`https://flora-staging.mdmv.qzz.io`) with the token
from the `FLORA_LOAD_TOKEN` repository secret. Rate/duration/VU inputs default
inside the harness caps; out-of-range values are refused by the harness (exit 2).

Before dispatching a run that should count as validation, the operator must:

1. **Attest the target caps** on the Coolify host (`docker stats` / cgroup
   `memory.max` on the Flora services): if limits show `max`/unlimited, stop —
   the drill is meaningless per §5.2 of the design research.
2. **Mint an org-scoped token** for staging (password login →
   `select-organization`) and store it as the `FLORA_LOAD_TOKEN` secret.
   Never paste it into workflow inputs or logs (the harness prints only a
   sha256 fingerprint prefix).
3. Dispatch with conservative inputs first (e.g. rate 5, 30 s) and only then
   raise toward the caps.

The labeling rule below applies unchanged: without the caps attestation a run
is bounded-smoke `[NV]` evidence, however green the workflow appears.

## Reading results — labeling rule

- A run counts as **2 vCPU/4 GB load validation** only when every
  precondition above holds; label it `[EV]` with host, caps proof, k6
  version and the results file.
- Anything else (shared dev host, generator on-target, caps unenforced,
  stub binaries) is **bounded-smoke evidence only** and must be labeled
  `[NV]` — it proves wiring, never capacity (031 §5.5/§7, NV-5).

## Teardown

Stop the target stack (`docker compose down`), remove the target volume if
disposable, and delete local result files that contain timing data you do
not want to keep. Results under `scripts/load/results/` are gitignored and
never committed.
