# Plan 218 — release prep automático no merge em main

Base `github/dev` fresca no ato da branch. Assessment: `.specify/assessments/218-auto-release-main/` (`Verdict: go`, Option 2).

1. **Config** (`cog.toml`): `tag_prefix = "v"`; `[changelog]` com `template = "remote"`, `remote = "github.com"`, `owner = "MDMV-Laboratorio-de-Solucoes-Digitais"`, `repository = "flora"`. Validar que `cog check`/`changelog` aceitam o arquivo sem erro de config.
2. **Workflow** (`.github/workflows/release-prep.yml`): gatilhos `push: branches: [main]` + `workflow_dispatch`; `permissions: contents: read`; concurrency `release-prep` sem cancel; `timeout-minutes: 10`; env mínimo. Steps: checkout@v4 SHA-pinado `fetch-depth: 0` → `taiki-e/install-action` SHA-pinado com `tool: cocogitto@7.0.0`, `fallback: none`, `checksum: true` → passo bash `set -euo pipefail` executando a derivação FR-003/FR-004/FR-005 (versão atual via `tomllib` do `Cargo.toml`; última tag via `git tag --sort=-v:refname` filtrada por regex `vX.Y.Z`; sugestão por regra a/b/c; changelog via `cog changelog` com range explícito; check via `cog check -l -i` quando há tag) → `$GITHUB_STEP_SUMMARY` → `upload-artifact` dos 3 arquivos com `if-no-files-found: error` nos obrigatórios.
3. **Simulação local** com cog 7.0.0 baixado (mesma versão pinada): (i) árvore atual sem tag → bootstrap `v<Cargo>`; (ii) tag local temporária `v<Cargo>` num ancestral de `main` (criada e apagada, nunca empurrada) → sugestão via `cog bump --auto --dry-run`, changelog restrito, `cog check -l -i` sobre o intervalo real — resultado registrado como observado.
4. **Gates/PR**: YAML parse; `check_deploy_workflows.py` (+self-test), `check_ci_canaries.py --self-test`, `check_ci_path_policy.py`, `check_gate_integrity.py`; PR com tríade.

Rollback: apagar `release-prep.yml` + `cog.toml`; nada mais depende deles (nenhum estado, nenhum segredo, nenhuma tag criada por eles).
