# Concept: rbac e hitl na transação tenant (RLS Fase 0h)

- **Slug**: `136-rls-rbac-hitl`
- **Created**: 2026-12-01
- **Recommended option**: Option B — Métodos `*_in_tx` nos repositórios + `TenantTx` única por handler (Argon2id e HITL fora da transação)

## Options

### Option A — Adiar migração de RBAC/HITL
- **Sketch**: Manter `rbac.rs` e `hitl.rs` em `db_pool`.
- **Appetite**: small
- **Trade-offs**: Zero esforço imediato, mas mantém lacuna bloqueante para `RLS-01`.
- **Rabbit holes**: Divergência crescente de padrões entre rotas.

### Option B — Métodos `*_in_tx` + `TenantTx` única por handler (Recommended)
- **Sketch**: Adicionar variantes `*_in_tx` em `Role`/`Membership`/`Session`/`User` repositories, converter guardas e handlers para uma `TenantTx` via `begin_tenant` + `finish_tenant_tx`, computando Argon2id antes da transação em `add_member` e emitindo recibo HITL após o commit.
- **Appetite**: small
- **Trade-offs**: Refactor contido e reversível; zero mudança de contrato HTTP ou migration.
- **Rabbit holes**: Segurar transação durante hashing Argon2id ou alterar precedência de erros 403/404/422.

## Recommendation

Adotar **Option B**, preservando precedência de status HTTP e desempenho do pool.

## Out of Scope (for the recommended option)

- Policies/FORCE em runtime, alterações de frontend e novos testes `db_` no gate.

## Assumptions to Validate

- `contract::rbac` (`6/6`) e `contract::hitl` (`3/3`) mantêm 100% de compatibilidade.
