# Plan - 176

1. `rust.yml`: job `changes` (checkout + `dorny/paths-filter` pinado por SHA (v4.0.3), `id: filter`) com filtros `ui`/`deps`; outputs.
2. `e2e-browser`: `needs: changes`, `if: needs.changes.outputs.ui == 'true'`; cache Bun (`~/.bun/install/cache`) e `bun install --frozen-lockfile`.
3. `supply-chain-vet`: `needs: changes`, `if: needs.changes.outputs.deps == 'true'`.
4. Nenhum required alterado.
5. Gates: YAML parse; `check_gate_integrity.py`; `check_deploy_workflows.py` + self-test.

## Riscos

- Filtro deve ser conservador: inclui todo código Rust/frontend e artefatos do e2e.
- Falha do `dorny` degrada só sinal advisory.
