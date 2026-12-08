# Test roadmap - 176

| # | Pré-condição | Ação | Resultado esperado | Superfície | Automatizável? |
|---|---|---|---|---|---|
| 1 | trabalho local | parse YAML do `rust.yml` | OK | CLI | sim |
| 2 | base | `python3 scripts/ci/check_gate_integrity.py` | PASS, 129 | CLI | sim |
| 3 | base | `python3 scripts/ci/check_deploy_workflows.py` e `--self-test` | PASS/PASS | CLI | sim |
| 4 | PR aberto | job `changes` nos dois eventos | `ui=true` (diff toca workflow), `deps=false` (sem paths de dependência) | CI remota | sim (remoto) |
| 5 | PR aberto | `e2e-browser` | executa e passa | CI remota | sim (remoto) |
| 6 | PR docs-only futuro | job `changes` | `ui=false`, `deps=false`; e2e/vet pulados | CI remota | sim (remoto, futuro) |

## Rollback

Reverter o merge.
