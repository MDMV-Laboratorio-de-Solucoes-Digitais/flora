# Feature Specification: 182 — janela de espera do gate-proof

**Feature Branch**: `fix/182-gateproof-wait-window`
**Created**: 2026-12-08
**Status**: Draft
**Input**: bug `.specify/bugs/182-gateproof-wait/`; runs 48132530086 / 48135249548 / 48148900448.

## User Scenarios & Testing

### US1 - Deploy em dev espera os proofs em vez de falhar na largada (P0)

Como operador, quero que um push em `dev`/`main` aguarde os proofs dos
required (até 1800s) em vez de falhar com deadline 0, mantendo o
fail-closed: sem proof, sem deploy.

**Acceptance Scenarios**:

1. Given push com `GH_TOKEN` exportado, when o verificador roda, then
  espera até 1800s e passa quando os proofs aterrissam — inclusive
  enquanto os check-runs estão `in_progress` (forma viva do incidente).
2. Given PR event, then deadline 0 (imediato; comportamento atual).
3. Given token ausente, then deadline 0 (local/self-test determinístico).
4. Given proofs que nunca chegam, then FAIL só ao estourar o deadline,
  com mensagem listando os contextos faltantes (sem vazar token).
5. Given workflow sem o pin `--wait-seconds 1800`, then
  `check_deploy_workflows.py` rejeita (mutação no self-test).

## Requirements

- FR-001: a classificação de pendente cobre check-runs indecisos
  (`in_progress`/`queued`/`pending`) — sem ela o poll saía na 1ª tentativa
  mesmo com deadline (bug vivo); falha completa para o poll na hora.
- FR-001b: `default_wait_seconds` honra `GITHUB_TOKEN`, `GH_TOKEN` e
  `GH_ENTERPRISE_TOKEN`; eventos de deploy = `push` + `workflow_dispatch`.
- FR-002: deadline default 1800s; linha canônica dos quatro workflows
  pina `--wait-seconds 1800`.
- FR-003: self-test cobre GH_TOKEN-only (regressão do incidente) e
  `workflow_dispatch`; `check_deploy_workflows` rejeita pin ausente.
- FR-004: nenhuma mudança em triggers, secrets, proteções, checks
  required ou semântica de aceitação do proof (fail-closed intacto).

## Success Criteria

- Self-tests locais PASS (gate-proof, deploy-workflows, integrity, path-policy).
- PR com os 4 required SUCCESS; pós-merge, push em dev com build-and-push
  passando do passo gate-proof (evidência viva; rerun como fallback).
