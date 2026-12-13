# Test roadmap — 218 release prep automático no merge em main

Scope: FR-001…FR-008. Venue: shell local com cog 7.0.0 (mesma versão pinada) sobre a árvore real + validadores offline. Nenhum push/tag foi feito (tag temporária local apagada; `ls-remote --tags` vazio ao fim).

| # | Step | Expected | Automatable |
|---|---|---|---|
| 1 | Derivação em árvore sem tag (bootstrap) | SUGGESTED = versão Cargo; MODE=bootstrap; CHECK=SKIPPED registrado; changelog completo rc=0 | yes |
| 2 | Derivação em worktree `github/main` com tag temporária `v<Cargo>` em ancestral (leve e anotada) | SUGGESTED via `cog bump --auto --dry-run`; changelog restrito ao intervalo; `cog check -l -i` executado com resultado observado | yes |
| 3 | YAML parse de `release-prep.yml` + `bash -n` do passo de derivação | parseia; gatilhos só push-main/dispatch | yes |
| 4 | Inspeção de superfície: grep por secrets/push/tag/release no workflow | nenhum secret, nenhum push/tag/release | yes |
| 5 | `check_deploy_workflows.py` (+self-test), `check_ci_canaries.py --self-test`, `check_ci_path_policy.py`, `check_gate_integrity.py` | todos PASS; pisos 170 intactos | yes |

Rollback: apagar `release-prep.yml` + `cog.toml` (e a seção, se houver); nenhuma tag/estado criado por eles.
