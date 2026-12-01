# Problem Definition: rbac e hitl na transação tenant (RLS Fase 0h)

- **Slug**: `136-rls-rbac-hitl`
- **Created**: 2026-12-01
- **Inputs used**: intake.md | research.md

## Problem Statement

Os 9 handlers de `rbac.rs` e `require_hitl_operator` em `hitl.rs` ainda executam queries fora de `TenantTx`, impedindo o cumprimento uniforme da Fase 0 de `RLS-01` antes da ativação futura de policies.

## Affected Users & Stakeholders

- **Users**: Administradores de organização e operadores HITL (`/api/v1/roles*`, `/api/v1/hitl/receipts`).
- **Stakeholders**: SWE e mantenedores de segurança/tenancy.

## Goals

- Executar toda guarda e consulta/mutação tenant-scoped em `rbac.rs` e `hitl.rs` sob `TenantTx` única com `reassert` + `commit`/`rollback`.

## Non-Goals

- Ativar policies/FORCE em runtime, alterar migrations SQL ou mudar status/DTOs HTTP.

## Success Metrics

- `contract::rbac` (`6/6`), `contract::hitl` (`3/3`), `check_gate_integrity.py` (`93 total`) e prova PG18 descartável PASS (baseline: sem `TenantTx` nos 9 handlers RBAC e em `hitl.rs`).

## Cost of Inaction

- Ligar `FORCE ROW LEVEL SECURITY` na Fase 4 falharia silenciosamente (fail-closed -> 0 linhas) em RBAC e HITL.

## Open Questions

- Nenhuma questão aberta.
