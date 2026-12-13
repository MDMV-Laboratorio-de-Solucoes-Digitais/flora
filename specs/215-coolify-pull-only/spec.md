# Spec 215 — Coolify pull-only guarantee (code half)

Assessment: `.specify/assessments/215-coolify-deploy-optimization/` (decision `go`, 2026-12-13). Recommended concept: Option 2.

## Objetivo
Garantir, pelo lado do repositório, que o build de imagem acontece uma única vez no GitHub (com cache) e que o Coolify apenas puxa e executa a imagem pré-construída — eliminando a compilação no servidor de runtime quando a auditoria confirmar apps Git-source, e eliminando o desperdício de build frio quando já forem pull-only.

## Requisitos
- FR-001 (auditoria, task zero): o runbook de deploy ganha um procedimento de auditoria por app (UUIDs já públicos) registrando fonte (imagem vs git), tag/digest referenciada, semântica de `force` observada e credencial de pull — campos a preencher pelo operador a partir da config viva do Coolify. Sem essa auditoria preenchida, a etapa operacional (reconfigurar app Git-source para imagem) não é executada por este ciclo.
- FR-002: os quatro workflows de deploy passam `cache-from`/`cache-to` (registry GHCR, ref de cache dedicada por imagem, `mode=max`) no `docker/build-push-action` — sem alterar tags publicadas (env + SHA), branch guards, gate-proof ou webhook.
- FR-003: os dois Dockerfiles usam BuildKit cache mounts (`cargo` registry+`target`; `npm` cache) de modo que um segundo build consecutivo no mesmo builder reutilize artefatos em vez de recompilar do zero. Nenhuma mudança de stage final/artefato produzido.
- FR-004: nenhum contrato de segurança enfraquece: `check_deploy_workflows.py` e seu `--self-test` verdes sem afrouxar regra; `fetch-depth`, gate-proof exato, `:latest`, webhooks distintos, `cancel-in-progress: false` intactos.
- FR-005: prova local de cache: dois builds Docker consecutivos do mesmo `Dockerfile` (arquitetura do host local, venue declarada) mostram o segundo reutilizando cache (sem recompilação de crates/pacotes); tempos registrados na evidência.
- FR-006: runbook atualiza a tabela de apps com o resultado da auditoria quando o operador a fornecer; até lá, registra explicitamente `pull vs rebuild: [NV] — auditoria pendente (NC-3)`.

## Critérios de aceite
- `check_deploy_workflows.py` + `--self-test` PASS; `check_gate_proof.py --self-test` PASS.
- Prova de cache (FR-005) na evidência, com venue e arquitetura declarados.
- Diff limitado a: 4 workflows (só parâmetros de cache), 2 Dockerfiles (só mounts), runbook, artefatos SDD desta spec. Nenhum outro workflow/secret/tag tocado.

## Não-objetivos
Reconfiguração de apps no Coolify (ato do operador/SWE após a auditoria); builder separado; mudança de provider; tuning de runtime; qualquer relaxamento do contrato de deploy.
