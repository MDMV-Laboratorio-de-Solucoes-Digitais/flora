# Idea Research: rbac e hitl na transação tenant (RLS Fase 0h)

- **Slug**: `136-rls-rbac-hitl`
- **Created**: 2026-12-01
- **Evidence confidence (overall)**: high

## Users & Demand

- Operadores e admins da organização chamando `/api/v1/roles*` e `/api/v1/hitl/receipts` exigem consistência transacional de tenancy antes da Fase 4 do ADR-0006 — [source: `docs/adr/0006-rollout-rls-sem-required-check-condicional.md`] (confidence: high).

## Prior Art

- `channels.rs`, `tasks.rs`, `workspaces.rs`, `notifications.rs`, `search.rs` e `files.rs` já usam `begin_tenant` + `finish_tenant_tx` — [source: `flora-api/src/routes/`] (confidence: high).

## Market & Context

- Padrão PostgreSQL 18 `set_config(..., true)` transaction-local evita vazamento de GUC entre conexões do pool `sqlx` — [source: `flora-core/src/rls.rs`] (confidence: high).

## Data & Constraints

- Argon2id (~50–500 ms CPU) em `add_member` e assinatura HMAC em `HitlReceiptAdapter::emit` não devem segurar conexão PostgreSQL — [source: `flora-api/src/routes/rbac.rs`, `hitl.rs`] (confidence: high).

## Evidence Against the Idea

- Abrir `TenantTx` em endpoints de leitura simples aumenta levemente o overhead de `BEGIN`/`COMMIT` por request; porém, é requisito obrigatório do ADR-0005/ADR-0006 para não zerar queries quando `FORCE ROW LEVEL SECURITY` for ativado na Fase 4 — [source: `docs/adr/0005-rls-multi-tenant-fail-closed.md`] (confidence: high).

## Gaps & Open Questions

- Nenhuma pendência bloqueante após separar pré-hashing Argon2id em `add_member`.

## Sources

- `docs/adr/0005-rls-multi-tenant-fail-closed.md` (host: local-repo, policy: internal)
- `docs/adr/0006-rollout-rls-sem-required-check-condicional.md` (host: local-repo, policy: internal)
