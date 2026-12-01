# Release — 136: rbac e hitl na transação tenant (RLS Fase 0h)

**Data**: 2026-12-01 · **Status**: proposto (tag e bump de manifests ficam com o SWE)

## SemVer

`0.21.0 → 0.22.0` — MINOR na linha documental de releases (os manifests permanecem em `0.1.0` até o SWE decidir o bump/tag). Mudança interna de isolamento transacional nos slices `rbac` e `hitl`, sem alteração de contrato HTTP, DTO, status ou schema SQL.

## Changelog

- `T-001` (`#467`): Métodos `*_in_tx` em `PgRoleRepository`, `PgMembershipRepository` (incl. `delete_with_role_in_tx`), `PgSessionRepository` e `PgUserRepository`.
- `T-002` (`#468`): Migração dos 9 handlers de `flora-api/src/routes/rbac.rs` e `require_hitl_operator` em `flora-api/src/routes/hitl.rs` para `TenantTx` via `begin_tenant` + `finish_tenant_tx`, preservando Argon2id e `HitlReceiptAdapter::emit` fora da transação.
- `T-003` (`#469`): `assert_tenant_guc_bound_and_not_leaked` em `contract::rbac` (`6/6`) e `contract::hitl` (`3/3`) + prova RLS/mutação em PG18 descartável (`roles`/`memberships`).

## Evidência de aceite

Ver `.specify/validations/136-rls-rbac-hitl/evidence.md` e `validate.md`.

## Rollback

1. Reverter os commits do PR do ciclo `136-rls-rbac-hitl` em `dev` via `git revert` explícito (sem force-push).
2. Nenhuma migration ou policy em runtime foi alterada.
