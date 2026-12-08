# Test roadmap - 175

| # | Pré-condição | Ação | Resultado esperado | Superfície | Automatizável? |
|---|---|---|---|---|---|
| 1 | trabalho local | parse YAML dos dois workflows | OK | CLI | sim |
| 2 | base | `python3 scripts/ci/check_gate_integrity.py` | PASS, 4 required, 129 | CLI | sim |
| 3 | base | `python3 scripts/ci/check_deploy_workflows.py` e `--self-test` | PASS/PASS | CLI | sim |
| 4 | PR aberto | `rust.yml` no evento push do branch | só `pull_request` roda validação? (push de branch não dispara) | CI remota | sim (remoto) |
| 5 | PR aberto | `db-tests` | 129/129 contratos com Postgres em tmpfs | CI remota | sim (remoto) |
| 6 | PR aberto | `e2e-browser` | SUCCESS | CI remota | sim (remoto) |
| 7 | PR aberto | medir duração dos jobs vs baseline | tabela antes/depois | CI remota | sim (remoto) |

## Rollback

Reverter o merge; se tmpfs quebrar o serviço, remover apenas a opção `--tmpfs` e o `POSTGRES_INITDB_ARGS`.
