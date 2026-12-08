# Evidence - 177 CI B2 (CI-177a)

**Ambiente**: worktree `.specify/queue/worktrees/177-ci-b2`, branch `feature/177-ci-repaginacao-b2`, 2026-12-08.
**Rótulos**: `[EV]` = comando executado e saída observada nesta data; `[NV]` = não executado / remoto / canário.

## Identificadores

- `head_commit_id` **local**: `f153bd8a9f60cb84d2456fc619ac1fd1d4ab5b84` [EV: `git rev-parse HEAD`, 2026-12-08T15:22Z].
- `head_commit_id` **de PR**: não aplicável nesta data — `gh pr list --head feature/177-ci-repaginacao-b2 --state all --json number,state,headRefOid,baseRefName,url` → `[]` [EV: 2026-12-08T15:19Z]. Preencher quando houver PR e registrar o head exato revisado.
- Nenhum merge, tag, deploy, promoção `dev→main` ou alteração de proteção/secret foi executado.

## Matriz passo → comando → saída → veredito

| Passo | Comando / ação | Saída observada | PASS/FAIL | Referência |
|---|---|---|---|---|
| 1 | `git rev-parse HEAD`; `git status --short --untracked-files=normal` | `f153bd8a9f60cb84d2456fc619ac1fd1d4ab5b84`; `?? .specify/assessments/177-ci-repaginacao-b2/`, `?? specs/177-ci-repaginacao-b2/` (antes da escrita destes artefatos) | PASS [EV] | terminal, 2026-12-08T15:22:39Z |
| 2 | `python3 -c 'import yaml,sys; [print(p, "OK", len(yaml.safe_load(open(p, encoding="utf-8"))["jobs"]), "jobs") for p in (".github/workflows/rust.yml", ".github/workflows/ci.yml")]'` | `.github/workflows/rust.yml OK 6 jobs` / `.github/workflows/ci.yml OK 1 jobs` (PyYAML 6.0.3) | PASS [EV] | terminal, 2026-12-08 |
| 3 | `python3 scripts/ci/check_ci_path_policy.py` | `ok policy version 1`; `ok shared set mirrored in rust.yml (10 paths)`; `ok unknown fallback present (23 patterns)`; `ok advisory jobs consider shared and unknown`; `ok required checks unchanged`; `ok no workflow-level paths: filter`; `ok nightly full run present in both workflows`; `ci-path-policy: PASS (7 checks)`, exit 0 | PASS [EV] | terminal, 2026-12-08T15:19:52Z |
| 4 | Cinco mutações em `/tmp/opencode/ci177-mutation` (cópia dos 4 arquivos; worktree intacta) | `drift_shared`: exit 1, `FAIL shared set drift: policy=[...] workflow=[..., '.specify/memory/constitution-X.md', ...]`; `no_unknown`: exit 1, `FAIL unknown filter must start with '**' (fail-open to full)`; `required_if`: exit 1, `FAIL db-tests: required check gained if: ['if: false']`; `paths_trigger`: exit 1, `FAIL rust.yml: workflow-level paths: leaves required checks pending`; `no_schedule`: exit 1, `FAIL nightly full run missing from ci.yml/rust.yml` | PASS [EV] | terminal, 2026-12-08T15:22Z |
| 5 | `python3 scripts/ci/check_gate_integrity.py` | `gate-integrity: PASS`; `ok job frontend-build present and non-vacuous` / `rust-build` / `db-tests` / `dependency-review`; `ok rust.yml contains 'cargo build --workspace'` / `'cargo test --workspace'`; `ok all 13 db contract floors intact (129 total)`; exit 0 | PASS [EV] | terminal, 2026-12-08T15:19:57Z |
| 6 | `python3 scripts/ci/check_deploy_workflows.py` | `deploy-workflows: PASS`; `ok 4 push-automated, branch-guarded, fail-closed deploy workflows` | PASS [EV] | terminal, 2026-12-08 |
| 7 | `python3 scripts/ci/check_deploy_workflows.py --self-test` | `deploy-workflow-self-test: PASS`, exit 0 | PASS [EV] | terminal, 2026-12-08T15:21:35Z |
| 8 | Leitura de `rust.yml`/`ci.yml` + saída do passo 3 | `if:` dos advisory com `schedule`/`ui` ou `deps`/`shared`/`unknown`; required sem `if:` exceto `dependency-review` PR-only documentado; nenhum `continue-on-error: true` em required; nenhum `paths:` no trigger | PASS [EV] | terminal + leitura, 2026-12-08 |
| 9 | Canário docs-only em PR | advisory pulados; quatro required verdes | `[NV]` (sem PR executado) | — |
| 10 | Canário `shared` em PR (`scripts/ci/**`) | `shared=true`; advisory executam | `[NV]` (sem PR executado) | — |
| 11 | Canário arquivo sem domínio em PR | `unknown=true`; advisory executam | `[NV]` (sem PR executado) | — |
| 12 | Canário vermelho plantado ⇒ agregador falha | agregador `if: always()` como required é Tier 4/DEFER; não há job agregador neste checkout | `[NV/DEFER]` | `decision.md` (tabela DEFER) |
| 13 | Run `schedule` real nos dois workflows | execução completa; advisory executam | `[NV]` | — |
| 14 | Checks required no head do PR + ACR + merge em `dev` | quatro required `completed/success` no head revisado | `[NV]` (`gh pr list` → `[]`) | 2026-12-08T15:19Z |
| 15 | Medição pós-merge vs baseline 8,75 min / 18,57 runner-min/PR | resultado medido e comparado; nenhum ganho numérico afirmado | `[NV]` | `STATE.md` (baseline) |

## Notas

- Os passos 3–7 foram executados no HEAD local `f153bd8a9…`; nenhum deles foi executado em runner do GitHub nesta sessão. Estado remoto/CI/deploy continua `[NV]`.
- O gate de política é complementar e determinístico; o oráculo autoritativo de merge permanece `check_gate_integrity.py` (passo 5).
- A cópia usada na mutação (passo 4) fica fora do checkout; nenhum arquivo de código, workflow, script ou gate da worktree foi alterado para produzir essas saídas.
- Correções de rótulo: `spec.md`/`plan.md` marcaram `check_gate_integrity.py` e parse YAML como `[NV]`; passos 2 e 5 acima os registram como `[EV]` nesta data, sem reescrever os documentos originais.
