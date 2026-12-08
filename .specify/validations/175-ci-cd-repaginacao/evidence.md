# Evidence - 175

Ambiente: worktree `.specify/queue/worktrees/175-ci-cd-repaginacao`; gates executados localmente em 2026-12-08. O workflow novo é validado ao vivo pelo próprio PR (eventos push do branch e pull_request).

| Passo | Comando / ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| E1 | parse YAML de `rust.yml`/`ci.yml` | ambos OK (dict, jobs esperados) | PASS | terminal |
| E2 | `python3 scripts/ci/check_gate_integrity.py` | PASS: 4 required não-vácuos, `cargo build/test --workspace`, 13 legs / 129 | PASS | terminal |
| E3 | `python3 scripts/ci/check_deploy_workflows.py` | PASS: 4 workflows de deploy branch-guarded/fail-closed | PASS | terminal |
| E4 | `python3 scripts/ci/check_deploy_workflows.py --self-test` | PASS | PASS | terminal |
| E5 | medição antes/depois | baseline 2026-12-08: Rust CI PR ~7–9m (`rust-build` 4m16, `db-tests` 4m40, `e2e-browser` 9m22), frontend ~1m; depois = runs deste PR | `[NV]` até medir | runs do PR |
| E6 | o próprio PR nos dois eventos | required verdes; `db-tests` 129/129; `e2e-browser` verde | pendente | checks do PR |

## Notas

- Fase A não altera required checks, proteção, pisos ou validadores; o gate autoritativo valida o workflow novo localmente e na CI do PR.
- O ganho de duração é `[NV]` até a comparação dos runs deste PR com o baseline.
