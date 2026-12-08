# Test Roadmap — 182 gate-proof wait window

Scope: FR-001..FR-004 + bug `182-gateproof-wait`. Surfaces: scripts de CI (self-tests) + workflows (estático) + run real pós-merge. Sem UI.

## Passos

1. `python3 scripts/ci/check_gate_proof.py --self-test` -> PASS (inclui regressão GH_TOKEN-only e workflow_dispatch=1800). automatizável: sim.
2. `python3 scripts/ci/check_deploy_workflows.py` + `--self-test` -> PASS (inclui mutação `wait pin removed`). automatizável: sim.
3. `python3 scripts/ci/check_gate_integrity.py` + `check_ci_path_policy.py` -> PASS. automatizável: sim.
4. PR: 4 required SUCCESS no head exato + ACR independente CORRECT. automatizável: sim.
5. Pós-merge em dev: observar o run `build-and-push` do push (deve passar do gate-proof: poll com deadline 1800s ou PASS imediato com proofs já publicados); se falhar por corrida residual, `gh run rerun` uma vez e registrar. automatizável: sim (somente leitura/observação).

## Rollback

Reverter o merge em dev; o verificador volta ao comportamento anterior (deploys vermelhos conhecidos) sem perda de segurança (fail-closed em ambos os estados).
