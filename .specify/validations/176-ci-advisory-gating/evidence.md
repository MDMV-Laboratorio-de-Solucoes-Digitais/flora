# Evidence - 176

Ambiente: worktree `.specify/queue/worktrees/176-ci-advisory-gating`; 2026-12-08.

| Passo | Comando / ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| E1 | parse YAML de `rust.yml` | OK, jobs `changes` + 5 existentes | PASS | terminal |
| E2 | `python3 scripts/ci/check_gate_integrity.py` | PASS: 4 required não-vácuos, `cargo build/test --workspace`, 13 legs / 129 | PASS | terminal |
| E3 | `python3 scripts/ci/check_deploy_workflows.py` | PASS (4 deploys branch-guarded) | PASS | terminal |
| E4 | `python3 scripts/ci/check_deploy_workflows.py --self-test` | PASS | PASS | terminal |
| E5 | PR do ciclo: `changes` e jobs advisory | `ui=true` (diff toca o workflow) → e2e executou e passou; `deps=false` (sem Cargo/lock/deny/supply-chain) → vet pulado, como esperado | PASS | checks do PR |
| E6 | skip em PR docs-only | `ui=false`/`deps=false` → e2e/vet pulados | `[NV]` (só verificável em PR documental futuro) | - |

## Notas

- Nenhum required ganhou `needs`/`if`; o caminho de skip é exclusivo de jobs advisory.
- O conjunto `ui` cobre todo código Rust e frontend, lockfiles, workflow e seeds do e2e; `deps` cobre manifestos, lockfile, `deny.toml` e `supply-chain/`.
