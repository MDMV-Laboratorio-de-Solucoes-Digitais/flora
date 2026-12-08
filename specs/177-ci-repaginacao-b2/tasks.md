# Tasks - 177 CI B2 (CI-177a)

**Branch**: `feature/177-ci-repaginacao-b2` | **Data**: 2026-12-08
**Spec**: `specs/177-ci-repaginacao-b2/spec.md` | **Decisão**: `.specify/assessments/177-ci-repaginacao-b2/decision.md` (`Veredito: go`, escopo `CI-177a`)
**HEAD local**: `f153bd8a9f60cb84d2456fc619ac1fd1d4ab5b84` [EV: `git rev-parse HEAD`, 2026-12-08]

Os IDs `T-001`…`T-010` são **idênticos** ao Test Mapping da spec (não há duplicata nem sinônimo). `[x]` = implementado **e** verificado localmente nesta worktree; `[ ]` = não executado, remoto, ou dependente de Tier 4. A escrita destes artefatos não alterou código, workflows, scripts nem gate.

- [x] **T-001** (FR-001) Publicar `ui`/`deps`/`shared`/`unknown` como outputs do job `changes` em `rust.yml`; verificado por inspeção do bloco `outputs` e pelo gate (`advisory jobs consider shared and unknown`) [EV: 2026-12-08].
- [x] **T-002** (FR-002) Declarar `ci-path-policy.json` (`version: 1`, `shared` com 10 caminhos, `docs`) e espelhar `shared` no filtro de `rust.yml`; gate: `shared set mirrored in rust.yml (10 paths)` [EV].
- [x] **T-003** (FR-003) Filtro `unknown` iniciando com `**` e negando todos os domínios declarados (23 padrões); gate: `unknown fallback present (23 patterns)` [EV]. Canário remoto de arquivo sem domínio permanece `[NV]` (T-005/T-010 do roadmap).
- [x] **T-004** (FR-004) `e2e-browser` e `supply-chain-vet` com `if:` contendo `schedule`, domínio original e `shared`/`unknown`; verificado por inspeção e pelo gate [EV]. Canário `shared` em PR permanece `[NV]`.
- [ ] **T-005** (FR-005) Canário PR docs-only: `docs=true`, advisory pulados, quatro required verdes — somente verificável em CI remoto [NV].
- [x] **T-006** (FR-006) Required checks intactos: `check_ci_path_policy.py` → `required checks unchanged` e `no workflow-level paths: filter`; `check_gate_integrity.py` → `PASS` (4 required não-vácuos, 13 legs / 129) neste HEAD local [EV]. Verificação no head do PR (quando existir) permanece `[NV]`.
- [x] **T-007** (FR-007) `schedule` com cron `'17 3 * * *'` em `rust.yml` e `ci.yml`; gate: `nightly full run present in both workflows` [EV]. Run noturno real permanece `[NV]`.
- [x] **T-008** (FR-008) Gate `scripts/ci/check_ci_path_policy.py`: `ci-path-policy: PASS (7 checks)`, exit 0 [EV]; mutação em **cópia temporária** (`/tmp/opencode/ci177-mutation`, sem tocar a worktree) provou exit 1 com finding nos cinco casos: deriva de `shared`, `unknown` ausente, required com `if:`, `paths:` no trigger e `schedule` ausente [EV: 2026-12-08].
- [x] **T-009** (FR-009) Gate auditável com stdlib (`json`, `re`, `sys`, `pathlib`; nenhum import de terceiros), sem substituir o oráculo: `check_gate_integrity.py` PASS e `check_deploy_workflows.py --self-test` PASS neste HEAD [EV]. Execução no head do PR permanece `[NV]`.
- [x] **T-010** (FR-010) Nenhuma superfície Tier 4 alterada: `git diff` dos quatro arquivos da fatia + tabela DEFER (motivo e gatilho) em `decision.md` [EV]. Canário vermelho plantado ⇒ agregador falha fica `[NV/DEFER]` (agregador `if: always()` como required é Tier 4).

**Resumo**: 9 `[x]`, 1 `[ ]` (T-005). Os itens `[NV]` assinalados dentro de tarefas `[x]` são verificações remotas/canário carried-forward, não concluídas.

## Referências

- Evidência: `.specify/validations/177-ci-repaginacao-b2/evidence.md`.
- Roteiro: `.specify/validations/177-ci-repaginacao-b2/test-roadmap.md`.
- Análise read-only: `specs/177-ci-repaginacao-b2/analyze.md`.
