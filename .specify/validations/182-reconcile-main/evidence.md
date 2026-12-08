# Evidência — reconciliação 182

- **Data**: 2026-12-08T18:42Z · **Head local**: merge de 492d09f30 em b5fc0c0d7
- `[EV]` comando executado + saída; `[NV]` remoto não observado.

| Passo | Comando | Saída | Resultado |
|---|---|---|---|
| 1 | `git fetch --all --prune`; `git merge-base --is-ancestor github/main github/dev` | exit 1 antes do merge | PASS `[EV]` |
| 2 | `git diff --stat github/dev..HEAD` | vazio | PASS `[EV]` |
| 3 | gates locais no head do merge | `check_gate_integrity.py` PASS (13 legs/132); `check_deploy_workflows.py` PASS; `--self-test` PASS; `check_gate_proof.py --self-test` PASS; `check_ci_path_policy.py` PASS (10 checks) | PASS `[EV]` 2026-12-08T18:45Z |
| 4 | check-runs no head exato | a preencher | pendente |
| 5 | ACR independente | a preencher | pendente |
| 6 | merge + recheque de ancestralidade | a preencher | pendente |
