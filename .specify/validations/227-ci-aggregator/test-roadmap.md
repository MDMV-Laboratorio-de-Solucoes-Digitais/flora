# Test roadmap 227 — agregadores CI (B3)

- [ ] Passo 1: `check_gate_integrity.py` local PASS (6 jobs validados, pisos 170).
- [ ] Passo 2: `check_ci_canaries.py` PASS + `--self-test` PASS (mutações 227 detectadas).
- [ ] Passo 3: `check_deploy_workflows.py` e `check_ci_path_policy.py` PASS; YAML válido nos 3 workflows.
- [ ] Passo 4: switch local com `gh` fake — dry-run imprime payloads; apply captura PUTs tipados e verifica.
- [ ] Passo 5: canário no PR — `ci-gate`/`rust-gate` SUCCESS no head exato; dry-run do workflow de switch dispatchado e arquivado.
- [ ] Passo 6: ACR independente + tríade antes do merge em dev.

Rollback: reverter o PR do código; a proteção viva não é tocada neste ciclo.
