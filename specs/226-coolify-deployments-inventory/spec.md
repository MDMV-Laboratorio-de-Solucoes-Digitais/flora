# Spec 226 — inventário de deploys do Coolify (fila visível sem painel)

Bug associado: `.specify/bugs/prod-deploy-queue/` (produção não refletia a spec 225 após merge+webhooks SUCCESS; causa = fila serializada de rebuilds Git-source no servidor).

## Objetivo
O workflow read-only `coolify-inventory.yml` passa a listar também os deploys recentes das aplicações Flora (status/commit/datas), para operador, SWE e Autonoma enxergarem a fila de deploys sem abrir o painel — e para as colunas de deploy da NC-3 no runbook deixarem de ser `[NV]` por falta de visibilidade.

## Requisitos
- FR-001: novo step no `coolify-inventory.yml`: `GET /api/v1/deployments?take=20`, filtrado no próprio runner para `application_name` começando por `Flora` (case-insensitive), saída TSV **somente** `[application_name, status, commit[0:12], created_at, finished_at]` — nunca `commit_message`, logs ou qualquer campo de segredo.
- FR-002: steps existentes (applications/services/databases) byte-idênticos; falha do novo step degrada com `WARN` (mesmo padrão dos demais), sem derrubar o inventário.
- FR-003: `python3 scripts/ci/check_deploy_workflows.py` (+ `--self-test`) e o oráculo de gates seguem verdes; nenhum outro workflow tocado.

## Critérios de aceite
- Dispatch manual **a partir da branch** mostra a seção `== deployments ==` com os apps Flora e seus status ao vivo (comparável à sonda direta de 2026-12-14).
- Baseline local do filtro `jq` reproduzido com amostra sintética antes do push.

## Não-objetivos
Disparar/cancelar deploy; ler logs de build; mudar fonte de app (NC-3 é ato do operador — item 2 do INBOX à Autonoma); tocar os workflows de deploy.

## Preservado (declarado)
Token apenas no env do runner; saída sempre filtrada por whitelist; endpoint e campos provados vivos por sonda read-only em 2026-12-14 (GET 200, items com `application_name/status/commit/created_at/finished_at`).
