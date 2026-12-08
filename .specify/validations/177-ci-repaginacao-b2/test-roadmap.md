# Test roadmap - 177 CI B2 (CI-177a)

**Data**: 2026-12-08 | **Spec**: `specs/177-ci-repaginacao-b2/spec.md`
**HEAD local**: `f153bd8a9f60cb84d2456fc619ac1fd1d4ab5b84` [EV: `git rev-parse HEAD`]

## Escopo

Validar que a seleção de jobs advisory é conservadora (`shared` versionado + `unknown ⇒ full`), que a rede noturna existe e que os quatro required checks não foram enfraquecidos. Não há mudança de comportamento de runtime: **superfície HTTP não é alterada e não há UI observável**. A superfície observável é CLI/git (`python3`, `gh`, `git`) e GitHub Actions (logs/checks lidos por CLI/API).

## Pré-condições

1. Worktree `177-ci-b2` com a fatia aplicada e sem alterações locais fora dos quatro arquivos + artefatos SDD.
2. Python 3.12+ (stdlib; PyYAML apenas para o parse completo do passo 2), `git`, `gh` autenticado para os passos remotos.
3. Para canários em PR: autorização para abrir PR de teste; para o canário vermelho plantado: agregador `if: always()` como required — **Tier 4, DEFER**, fora desta fatia.
4. Nenhuma etapa remota foi executada até a data deste documento; todas estão marcadas `[NV]` até execução ao vivo.

## Passos

| # | Ação | Resultado esperado | Superfície | Automatizável? |
|---|---|---|---|---|
| 1 | `git status --short` e `git rev-parse HEAD` | Apenas a fatia + artefatos SDD; HEAD `f153bd8a9…` | CLI/git | sim |
| 2 | Parse YAML completo dos dois workflows com PyYAML | `rust.yml` OK (6 jobs); `ci.yml` OK (1 job) | CLI | sim |
| 3 | `python3 scripts/ci/check_ci_path_policy.py` | `ci-path-policy: PASS (7 checks)`, exit 0 | CLI | sim |
| 4 | Cinco mutações em cópia temporária (deriva `shared`, `unknown` ausente, required com `if:`, `paths:` no trigger, `schedule` ausente) | exit 1 com o finding correspondente em cada caso; worktree intacta | CLI | sim |
| 5 | `python3 scripts/ci/check_gate_integrity.py` | `PASS`: 4 required não-vácuos, 13 legs / 129 | CLI | sim |
| 6 | `python3 scripts/ci/check_deploy_workflows.py` | `PASS`: 4 deploys branch-guarded e fail-closed | CLI | sim |
| 7 | `python3 scripts/ci/check_deploy_workflows.py --self-test` | `deploy-workflow-self-test: PASS` | CLI | sim |
| 8 | Inspeção dos `if:` de `e2e-browser`/`supply-chain-vet` e dos required | Advisory com `schedule`/domínio/`shared`/`unknown`; required sem `if:` (exceto `dependency-review` PR-only) e sem `continue-on-error: true` | CLI | sim |
| 9 | Canário docs-only em PR (alterar apenas `docs/**`/`**/*.md`) | `docs=true`, `ui/deps/shared/unknown=false`; advisory **pulados**; os quatro required `completed/success` (agregador de required verde) | CI remota | sim (remoto) — `[NV]` |
| 10 | Canário `shared` em PR (alterar `scripts/ci/**`) | `shared=true`; `e2e-browser` e `supply-chain-vet` **executam**; required verdes no head exato | CI remota | sim (remoto) — `[NV]` |
| 11 | Canário arquivo sem domínio declarado (novo diretório fora dos filtros) | `unknown=true`; advisory executam (fail-open para full) | CI remota | sim (remoto) — `[NV]` |
| 12 | Canário vermelho plantado ⇒ agregador falha | Requer agregador único `if: always()` como required; item Tier 4 **DEFER** — não executável nesta fatia | CI remota | não nesta fatia — `[NV/DEFER]` |
| 13 | Observar um run `schedule` real nos dois workflows | Execução completa; advisory executam mesmo com outputs falsos; required presentes | CI remota | sim (remoto) — `[NV]` |
| 14 | PR: checks required no head exato + ACR independente + merge em `dev` | Quatro required `completed/success` no head revisado; ACR registrada; merge sem force-push | `gh`/CI remota | sim (remoto) — `[NV]` |
| 15 | Medição pós-merge (100 runs de `pull_request`, janela equivalente) | p50 de duração e runner-min/PR comparados à baseline 8,75 min e 18,57 runner-min/PR; ganho não prometido | `gh`/CI remota | sim (remoto) — `[NV]` |

## Rollback

Reverter o commit `f153bd8a9…` (ou o PR que o contiver) em `dev`, restaurando os quatro arquivos da fatia; reexecutar os passos 3, 5 e 7. Não alterar branch protection, contextos required, secrets, deploy nem cache como parte do rollback. Promoção `dev→main` e tag/release são human-gated e não fazem parte deste roadmap.
