# Evidence — 182 gate-proof wait window

Executed 2026-12-08 in worktree `.specify/queue/worktrees/182-gateproof-wait-window`
(fix/182-gateproof-wait-window) at dev@a061cf010 + fix. Live-log root cause
from run 48148900448 (job 147770328613): `proof poll: 1 attempt(s), deadline
600s` at 20:02:52Z while rust-build ran until 20:05:44Z — the wait engaged
but `is_pending` rejected the `status='in_progress'` lines.

| Step | Command / action | Observed | PASS/FAIL | Capture |
|---|---|---|---|---|
| 1 live root cause | `gh run view 48148900448 --log` + check-runs API | deadline 600s, 1 attempt; proofs landed 20:03-20:05Z (gate-proof statuses pass on #703) | [EV] diagnosis | GitHub run URL in PR body |
| 2 self-test | `python3 scripts/ci/check_gate_proof.py --self-test` | PASS (faithful live-shape regression: missing+in_progress -> poll -> complete; fail-fast on completed failure; 1800/workflow_dispatch; GH_TOKEN-only) | PASS | terminal |
| 3 deploy oracle | `check_deploy_workflows.py` + `--self-test` | PASS (incl. new `wait pin removed` mutation) | PASS | terminal |
| 4 other gates | `check_gate_integrity.py`; `check_ci_path_policy.py`; py_compile | PASS 13/135; PASS 10 checks; OK | PASS | terminal |
| 5 env probe | GH_TOKEN=x -> default_wait_seconds(push/workflow_dispatch/pull_request) | 1800 / 1800 / 0 | PASS | terminal |
| 6 remote | PR required checks + independent ACR | recorded on the PR | see PR | GitHub URL |
| 7 live post-merge (1st attempt) | push run 48155718036 after #704 merge | FAIL at 20:38:09Z after correct polling (4 attempts, deadline 1800s): `proof target_url run 48155717998 does not match check-run run(s) ['48155732581']` — second defect (proof bound to latest run only) | FAIL -> 182b | https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/48155718036 |
| 8 182b fix | run-id cross-check over all successful same-SHA runs + regression `proof from earlier successful run` | self-test PASS; deploy oracles PASS | PASS (local) | terminal |
| 9 live post-182b | push run 48155718036-primeira tentativa pos-#704 | FAIL (defeito 2, ver passo 7) | FAIL -> 182b | https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/48155718036 |
| 10 live final (182b) | push run 48199829200 (dev@5ccc989d6, pos-#705) | `gate-proof: PASS`, `proof poll: 11 attempt(s), deadline 1800s` as 00:57:16Z; GHCR login/build/webhook executaram; run `completed/success` as 00:59:49Z | PASS | https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/48199829200 |
| 11 live 182c | push runs 48204653000 (api) + 48204652971 (web) em dev@c56a309e1 (pos-#707) | ambos `gate-proof: PASS` (10 attempts, 1800s) as 01:29:45/46Z; runs `completed/success`; o web — que falhou no snapshot em 48199829221 — passou | PASS | https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/48204653000 |

No UI surface: browser capture dispensed (CI scripts/workflows only).
