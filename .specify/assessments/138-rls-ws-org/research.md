# Idea Research: Fechamento da Fase 0 de RLS (org, websocket e select_organization)

- **Slug**: `138-rls-ws-org`
- **Created**: 2026-12-01
- **Evidence confidence (overall)**: high

## Users & Demand

- Todos os handlers tenant-scoped precisam executar sob `TenantTx` antes que a Fase 4 (policies + `FORCE ROW LEVEL SECURITY` em runtime) possa ser avaliada — [source: `docs/adr/0006-rollout-rls-sem-required-check-condicional.md`] (confidence: high).

## Prior Art

- `PgChannelRepository::find_by_id_in_tx` e `PgMessageRepository::create_in_tx` já existem em `flora-core` — [source: `flora-core/src/repositories/{channel,message}_repository.rs`] (confidence: high).
- `PgRoleRepository::create_in_tx`, `PgMembershipRepository::{create_in_tx,find_by_user_and_organization_in_tx}` e `PgSessionRepository::create_in_tx` já existem desde o ciclo 136 — [source: `flora-core/src/repositories/`] (confidence: high).

## Market & Context

- ADR-0005 especifica que `users` e consultas pré-org (como `list_user_orgs` discovery / lookup inicial de `jti`) ficam fora do escopo do GUC até `select-organization` — [source: `docs/adr/0005-rls-multi-tenant-fail-closed.md`] (confidence: high).

## Data & Constraints

- Broadcast Valkey e enrichment de autor em `users` no `websocket.rs` devem permanecer fora da `TenantTx` para não segurar conexão nem bloquear entrega best-effort — [source: `flora-api/src/routes/websocket.rs`] (confidence: high).

## Evidence Against the Idea

- Abrir `TenantTx` em `create_org` exige pré-gerar `org.id` (`Organization::new` já gera `Uuid::now_v7()`); em `select_organization`, a sessão antiga `Uuid::nil()` não pertence à `req.organization_id`, exigindo que apenas a checagem de membership e a criação da nova sessão rodem sob o GUC da nova org — [source: `flora-api/src/routes/auth.rs`] (confidence: high).

## Gaps & Open Questions

- Nenhuma ambiguidade restante.

## Sources

- `docs/adr/0005-rls-multi-tenant-fail-closed.md` (host: local-repo, policy: internal)
- `docs/adr/0006-rollout-rls-sem-required-check-condicional.md` (host: local-repo, policy: internal)
