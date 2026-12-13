# Adversarial — security contract of the current Coolify deploy path (215)

Axis question: what security contract do the current deploy workflows enforce, and
which properties must any optimization preserve to avoid silently opening the deploy path?
Evidence only — no decisions. HEAD inspected: `7fe13a9c38686df41e969cd43ac19128201c14b2`
(branch `docs/215-e2e-authenticated-evidence`).

Offline validator runs this session (all exit 0): `check_deploy_workflows.py`
(`deploy-workflows: PASS`, "4 push-automated, branch-guarded, fail-closed deploy
workflows"), its `--self-test` (`PASS`), `check_gate_proof.py --self-test` (`PASS`),
`check_endpoints.py --self-test` (`PASS`).

## 1. Enforced properties (each cited)

### 1.1 Trigger and branch binding — no deploy from PR/schedule/other refs

- Exactly two triggers per workflow: filtered `push` + `workflow_dispatch` backup;
  `pull_request`, `schedule`, `workflow_run`, `repository_dispatch` are forbidden
  (`.github/workflows/docker-staging.yml:7-17` and identical shape in the other
  three; enforced at `scripts/ci/check_deploy_workflows.py:60,139-151`).
- `on.push.branches` must equal exactly the one expected branch — unfiltered or
  wildcard push is rejected (`check_deploy_workflows.py:102-128,147-151`;
  self-test mutations at `:275-278`).
- Job-level guard `github.ref == 'refs/heads/<branch>'` in every workflow
  (`docker-staging.yml:30`, `docker-frontend.yml:30`,
  `docker-production-api.yml:30`, `docker-staging-web.yml:30`); the foreign
  environment's ref must not appear anywhere in the file
  (`check_deploy_workflows.py:153-158`). A `workflow_dispatch` sent from the
  wrong branch is therefore skipped by the job guard, not deployed.

### 1.2 Environment separation (staging ≠ production, API ≠ web)

- One pinned tuple per workflow — (branch, image tag, webhook secret, environment)
  — in `SPEC` (`check_deploy_workflows.py:32-58`): staging ← `dev`,
  production ← `main`; `flora:` vs `flora-web:`; four distinct webhook secret names.
- Each workflow may contain exactly its own webhook secret and no other
  (`check_deploy_workflows.py:167-171`); reuse of the production webhook in a
  staging workflow is a named self-test mutation (`:293-296`).
- Any other `*.yml` workflow in `.github/workflows/` mentioning any of the four
  webhook secrets is rejected (`check_deploy_workflows.py:217-223`) — a fifth
  deploy path cannot quietly reuse a deploy webhook.
- Deleting/renaming one of the four workflows fails the guard
  (`check_deploy_workflows.py:211-215`).

### 1.3 Image tags — environment + immutable SHA, never `:latest`

- Every workflow pushes two tags: the environment tag (e.g.
  `flora:staging`, `docker-staging.yml:65-67`; `flora-web:production`,
  `docker-frontend.yml:66-68`) and the immutable `:${{ github.sha }}` tag.
- `:latest` is rejected anywhere in the file, and a foreign-environment tag in a
  workflow is rejected (`check_deploy_workflows.py:172-179`; mutations `:309-313`).
  Note the collision this prevents: staging-API and production-API share the repo
  name `flora`, so a single `:latest` would merge the two environments' images.

### 1.4 Gate proof — no publish/deploy without same-SHA/tree required-check proof

- Canonical exact line in all four workflows
  (`.github/workflows/docker-staging.yml:41-44` and equivalents):
  `check_gate_proof.py --sha "$GITHUB_SHA" --repo "$GITHUB_REPOSITORY" --event "$GITHUB_EVENT_NAME" --wait-seconds 1800`,
  with `GH_TOKEN: ${{ github.token }}` scoped to that step only.
- The validator pins that line byte-for-byte, including the 1800 s wait pin
  (`check_deploy_workflows.py:65-77,198-199`; mutations for altered SHA, tree
  override and removed wait pin at `:317-326`).
- Full checkout is mandatory (`fetch-depth: 0`, `docker-staging.yml:35-37`;
  `check_deploy_workflows.py:78-80,196-197`) so the SHA's tree can be resolved.
- Ordering: proof runs **before** the fail-closed guard, GHCR login, image
  build/push and the Coolify webhook (`check_deploy_workflows.py:81-86,200-205`;
  same ordering re-checked inside the verifier itself at
  `scripts/ci/check_gate_proof.py:406-423`). Consequence: an unproven image never
  reaches GHCR — not merely "webhook withheld after publish".
- `checks: read` permission is required so the verifier can read check-runs
  (`docker-staging.yml:23-26`; `check_deploy_workflows.py:194-195`).
- Proof acceptance rules (`scripts/ci/check_gate_proof.py:209-331`):
  - required jobs are `frontend-build`, `rust-build`, `db-tests`,
    `dependency-review` (`:49`); on `push`/`workflow_dispatch` the PR-only
    `dependency-review` is excluded because it cannot publish on push (`:50-54,83-87`);
  - latest `gate-proof/<tree>/<job>` status on the SHA must be `success`, and a
    later failing status invalidates it (`:230-258`);
  - latest check-run for the job must have `head_sha == sha`, `status=completed`,
    `conclusion=success`; a later failed check-run invalidates (`:233-242,311-330`);
  - proof `target_url` must point at a run of **this** repository and its run id
    must belong to a completed/success run of that job on that SHA (`:262-309`);
  - checked-out `HEAD` must equal `GITHUB_SHA`, and the tree is derived from the
    SHA (`:903-909`); combined-status SHA mismatch is fatal (`:930-934`);
  - any `gh` API/parse error is a failure, never a pass (`:145-179,949-959`).
- Polling semantics: deploy events with a token wait up to 1800 s (15 s poll,
  bounded backoff; `check_gate_proof.py:61-64,99-107,382-403`); a completed
  failure anywhere stops the poll immediately and is never classed pending
  (`:348-379`). Tokens are redacted from all output (`:122-127`), and timeout
  messages carry no payload/URL/token (`:334-345`).
- Publishers: the required jobs publish their proof only as the last step after
  the whole job succeeded, with `statuses: write`
  (`.github/workflows/rust.yml:170-187` for `rust-build`; `statuses: write` also
  at `rust.yml:119,195,328` and `.github/workflows/ci.yml:23,72-85`); fork PRs
  (read-only token) publish no proof (`rust.yml:176-181`), so a fork-origin SHA
  cannot satisfy a deploy.
- The deploy-contract validator itself runs inside the required `rust-build` job,
  before that job publishes its proof (`.github/workflows/rust.yml:162-169,170-187`):
  a workflow/validator change that breaks the contract also blocks the
  `rust-build` gate-proof, i.e. blocks deploy twice.

### 1.5 Fail-closed webhook execution — a run cannot go green without deploying

- Missing-webhook guard before any publish: if `(push || inputs.deploy)` and
  the webhook secret is empty, the step emits `::error::… is not configured`
  and `exit 1` (`.github/workflows/docker-staging.yml:46-50`, equivalents in the
  other three). Enforced at `check_deploy_workflows.py:160-163,185-187`.
- Webhook step fires on every `push`, and on manual dispatch when `inputs.deploy`
  is set (`docker-staging.yml:69-76`); validator pins this exact condition
  (`check_deploy_workflows.py:61-63,164-165`; mutations `:281-292`).
- `curl --fail` makes any HTTP error fail the step (no vacuous green); no step
  may use `continue-on-error: true` (`check_deploy_workflows.py:188-189`;
  mutation `:301-304`).
- `cancel-in-progress: false` is mandatory and `true` is rejected, per-workflow
  concurrency group (`docker-staging.yml:19-21`;
  `check_deploy_workflows.py:181-184`; mutation `:297-300`) — an in-flight deploy
  is queued, not aborted.
- Least-privilege job permissions: `contents: read`, `checks: read`,
  `packages: write` only (`docker-staging.yml:23-26`; `packages: write` presence
  enforced at `check_deploy_workflows.py:190-191`).

### 1.6 Secret handling in the workflows

- Webhook URL enters via a per-workflow secret into job env `DEPLOY_WEBHOOK`
  (`docker-staging.yml:32-33` and equivalents; distinct name per workflow, §1.2).
- The Coolify bearer token is step-scoped to the webhook step only
  (`API_TOKEN: ${{ secrets.COOLIFY_API_TOKEN }}`, `docker-staging.yml:71-76`); the
  gate-proof token is likewise step-scoped (`docker-staging.yml:42-44`); GHCR
  login uses `secrets.GITHUB_TOKEN` (`docker-staging.yml:52-57`).
- The trigger call is `curl --fail --silent --show-error --max-time 30 -X POST`
  with `Authorization: Bearer $API_TOKEN` and no body
  (`docker-staging.yml:74-76`); no secret value is printed by any step.
- Known shared credential: the **same** secret name `COOLIFY_API_TOKEN` is the
  bearer for all four workflows/environments
  (`docker-staging.yml:73`, `docker-staging-web.yml:74`,
  `docker-frontend.yml:74`, `docker-production-api.yml:73`). Separation between
  environments rests on the distinct webhook URLs, not on distinct API tokens.

### 1.7 Post-deploy endpoint contract (operator-run, not a workflow gate)

- `scripts/deploy/check_endpoints.py` is a read-only preflight: "No secrets are
  read; only URLs and response metadata are printed" (`:2-7`).
- It enforces: web `/` and `/config.js` 200 with exact
  `"apiBaseUrl":"<api_url>"` (`:77,79-86`); API `/health`, `/health/ready`,
  `/metrics`, `/api/v1/bootstrap/status` 200 with an `available` field
  (`:88-105`); CORS preflight `access-control-allow-origin` exactly equal to the
  web origin (`:107-116`); web and API must be different origins (`:118-120`).
- It is **not invoked by any of the four deploy workflows** (full-text inspection
  of `docker-*.yml`): webhook acceptance by the workflow is not proof that the
  Coolify deployment finished healthy or that the split-origin contract holds.

## 2. Naive optimizations that would weaken §1 (evidence	mapped)

| Naive change | Property weakened | Guard that currently rejects it |
|---|---|---|
| Skip/shorten gate proof "for speed"; build in parallel and check proof later | §1.4 entirely; unproven image reaches GHCR env tag (§1.4 ordering) | Exact-line pin + ordering (`check_deploy_workflows.py:69-86,198-205`); mutations `:315-326` |
| Reduce `--wait-seconds 1800` | §1.4 (races slow proofs; verifier comment `check_gate_proof.py:102-105`) | Wait pin is part of canonical line (`check_deploy_workflows.py:71,324`) |
| Shallow checkout (`fetch-depth: 1`) to save time | §1.4 tree resolution | `check_deploy_workflows.py:78-80,196-197`; `check_gate_proof.py:421-422` |
| Let Coolify auto-deploy from git branch / polling instead of GHCR+webhook | §1.1, §1.4, §1.5 all bypassed outside this repo; deleting the workflows also fails §1.2 existence check | Workflows are the only deploy path in-repo (`check_deploy_workflows.py:211-215`); Coolify-side setting is **[NV]** (§4) |
| One shared/reused webhook secret "to simplify" | §1.2 environment separation | `check_deploy_workflows.py:167-171,293-296` |
| Merge 4 workflows into 1 matrix/reusable workflow | §1.1/§1.2 singletons (one branch/tag/webhook per file) | Per-file exact-match checks (`:147-179`); would need `SPEC` redesign, not just YAML |
| `:latest` tags for simpler Coolify pull/rollback | §1.3; staging/production `flora` collision | `check_deploy_workflows.py:174-179,309-312` |
| `cancel-in-progress: true` to clear queue faster | §1.5 (aborts live deploy) | `check_deploy_workflows.py:181-184,297-300` |
| `continue-on-error` / drop `--fail` on the webhook `curl` | §1.5 silent-green deploy | `check_deploy_workflows.py:188-189,301-304` (the `--fail` flag itself is in YAML text, `docker-staging.yml:75`, but not pinned by the validator — §3) |
| Add `pull_request`/`workflow_run` deploy trigger (preview deploys) | §1.1 trigger allowlist | `check_deploy_workflows.py:60,143-146` |
| Flip `workflow_dispatch` input `deploy` default to `false` | §1.5 on the manual path: image still pushed to env tag, webhook silently not fired, fail-closed guard also gated on `inputs.deploy` (`docker-staging.yml:47,70`) | **Not pinned by the validator** — it pins the `if:` conditions (`:61-63,160-165`) but never checks `default: true` (`docker-staging.yml:15-17`); see §3 |
| Promote staging image to production by retagging instead of rebuilding from `main` | §1.1/§1.4 production binding (proof is evaluated against the production workflow's own `GITHUB_SHA`/`HEAD`, `check_gate_proof.py:903-905`) | Current workflows each build from their own branch checkout; no digest/promotion path exists in repo |

## 3. Observed gaps — present in YAML reality, NOT pinned by the validator

These are absences in `check_deploy_workflows.py` (verified by inspection; the
validator checks strings/conditions enumerated in §1 only):

- `default: true` of the `deploy` dispatch input (§2, last-but-one row).
- The `COOLIFY_API_TOKEN` name/presence: the validator never mentions it; a
  missing/empty bearer is not pre-flighted like the webhook — failure would
  surface only at the final `curl --fail` step, after the image is published.
- `curl --fail`, the `Authorization: Bearer` header, `push: true`, platform
  (`linux/arm64`) and runner are in the YAML text
  (`.github/workflows/docker-staging.yml:31,59-76`) but not asserted.
- The immutable `:${{ github.sha }}` tag line is not asserted (only the
  environment tag substring is, `check_deploy_workflows.py:172-173`).
- Permissions are presence-checked for `checks: read` and `packages: write`
  only; broadening (e.g. adding `contents: write`) is not rejected.
- Action references are mutable major tags (`actions/checkout@v4`,
  `docker/login-action@v3`, `docker/build-push-action@v6`,
  `docker-staging.yml:35,53,60`); pinning to commit SHAs would itself break the
  `actions/checkout@v4` regex (`check_deploy_workflows.py:78-79`) unless the
  validator is updated in the same change.
- No GitHub `environment:` key on any job (separation is by secret/tag/branch
  naming + static validator, not GitHub Environment protection rules); no
  `persist-credentials: false` on checkout; `DEPLOY_WEBHOOK` is job-level env
  (`docker-staging.yml:32-33`), visible to every step, though only the webhook
  step re-exports it (`:71-73`).
- Legacy gate proofs without a numeric run id in `target_url` pass with only an
  explicit `[NV]` note, by documented policy (`check_gate_proof.py:21-22,281-284`;
  notes do not fail the run, `:952-959`).
- Self-reference limit [INF]: the validator and the workflows live in the same
  repo/tree; a change that weakens both together is caught only by branch
  protection / required checks / review outside this text contract — the
  validator's mutations (`check_deploy_workflows.py:274-327`) prove it rejects
  weakening patterns in isolation, not a coordinated edit of guard + workflow
  + guard-invocation (`rust.yml:166-169`).

## 4. [NV] — requires Coolify/GitHub-live configuration (not in this repo)

- [NV] Coolify app settings per app: build pack (Dockerfile-from-git vs prebuilt
  GHCR image), auto-deploy on push toggle, which tag it pulls (`:staging` /
  `:production` / `:sha`), `force` flag inside each webhook URL secret value,
  healthcheck/rollback configuration. Repo-side evidence is a dated runbook
  snapshot only (`docs/governance/deploy-coolify-cloudflare.md:33-35,37-61,143`);
  the workflows themselves only push images and POST the webhook.
- [NV] Scope of the shared `COOLIFY_API_TOKEN` in Coolify (global vs per-app /
  per-environment) and whether the webhook URL alone (without bearer) triggers
  a deploy there; also whether its response is synchronous deploy completion
  or asynchronous acceptance.
- [NV] Live existence/scope of the five referenced GitHub secrets and branch
  protection on `dev`/`main` (runbook claims presence after 2026-11-23,
  `docs/governance/deploy-coolify-cloudflare.md:33`; remote state not re-read here).
- [NV] GHCR package visibility/pull permissions and whether Coolify host network
  egress/pull can be observed from repo evidence — no, it cannot.
