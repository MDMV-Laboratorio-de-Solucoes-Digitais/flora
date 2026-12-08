# Plan — 182

1. `scripts/ci/check_gate_proof.py`: DEPLOY_EVENTS + has_api_token + 1800 + docstring/help + self-test (1800, workflow_dispatch, GH_TOKEN-only).
2. Quatro `docker-*.yml`: pin `--wait-seconds 1800` na linha canônica.
3. `scripts/ci/check_deploy_workflows.py`: GATE_PROOF_LINE/STEP atualizados + mutação `wait pin removed`.
4. Gates locais; PR->dev; ACR; merge; babysit do push-run de dev (prova viva) com rerun se necessário.
