# Spec 217 — load generator via GitHub Actions

Assessment: `.specify/assessments/217-load-generator-actions/` (decision `go`, rota curta declarada; decisão Q6 do SWE registrada em 2026-12-13).

## Objetivo
Codificar o caminho de gerador off-box (decisão Q6-A) como workflow manual do GitHub Actions sobre o harness spec 210 **inalterado**, de modo que a carga real dependa apenas da atestação de caps e do token do operador.

## Requisitos
- FR-001: workflow `load-staging.yml` com gatilho **apenas** `workflow_dispatch` (inputs numéricos `rate`/`duration_secs`/`max_vus` com defaults dentro dos caps do harness); nenhum trigger por push/PR/agenda.
- FR-002: job em runner standard `ubuntu-latest` (grátis para repos públicos — o `flora` é PUBLIC), `timeout-minutes ≤ 15`, `permissions: contents: read`, concurrency de grupo único com `cancel-in-progress: false`.
- FR-003: k6 instalado no runner via `grafana/setup-k6-action@v1`; o passo de carga invoca `scripts/load/run-seed-load.sh` **sem modificá-lo** — opt-in, denylist de produção, caps numéricos e fingerprint de token permanecem enforcement único do harness.
- FR-004: alvo fixo `https://flora-staging.mdmv.qzz.io` via env; token somente via secret `FLORA_LOAD_TOKEN` (nunca input, nunca echo); sem `ALLOW_PROD_LOAD` em nenhum lugar do workflow.
- FR-005: resultados JSON do harness sobem como artifact (`scripts/load/results/*.json`, `if-no-files-found: warn`).
- FR-006: `scripts/load/README.md` documenta o caminho Actions: pré-condições (atestação de caps via `docker stats`, token org-scoped em secret), como disparar, e a regra de rótulo (`[EV]` só com atestação; senão bounded-smoke `[NV]`).
- FR-007: nenhum validador enfraquece — `check_deploy_workflows.py` (+self-test), `check_ci_canaries.py` (+self-test), `check_ci_path_policy.py` e `check_gate_integrity.py` verdes; o novo arquivo não contém nenhum dos quatro secrets de webhook dos workflows de deploy.

## Critérios de aceite
- Caminhos de recusa locais do harness intactos: sem `ALLOW_LOAD` → exit 2; sem token → exit 2; com token fake e sem k6 local → exit 2 no check do k6 (evidência registrada).
- YAML do workflow parseia; inputs respeitam os caps do harness por construção (defaults) e por enforcement em runtime (exit 2 fora da faixa).
- Nenhum outro workflow, check requerido ou piso alterado (oráculo 170 intacto).

## Não-objetivos
Agendamento de carga; alvo de produção; alteração de limiares/caps do harness; atestação de caps ou emissão de token (atos do operador); runner larger/self-hosted.
