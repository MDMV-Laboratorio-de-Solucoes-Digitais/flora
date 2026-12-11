# Research — 190 workspace export

Fontes primárias (código vigente em `github/dev@042f30e64`, lido em 2026-12-11):

- Precedente direto: `flora-api/src/routes/tasks.rs` `export_tasks` — `AuthExtractor` + `require_org` + `TenantTx` (`begin_tenant`/`finish_tenant_tx`) + `require_member_in_tx` + `ensure_workspace_in_org_in_tx` + `PgTaskRepository::list_all_for_export_in_tx` (sem paginação, `is_deleted=false`, ORDER BY created_at,id) + headers attachment.
- Repos com variantes `*_in_tx` sobre o executor tenant-bound: channel `find_by_workspace_id_in_tx`, message `find_by_channel_id_after_in_tx` (keyset ASC), note `list_by_workspace_in_tx` (Vec completa), file `find_by_workspace_id_in_tx` (paginado, `Pagination` com teto 100 via `resolved_limit` → loop por offset até página curta), membership `find_by_organization_id_in_tx`, workspace via guard `ensure_workspace_in_org_in_tx` (422 cross-org).
- `Page<T>` não carrega total — completude por loop até página vazia/curta.
- Limites conhecidos: montagem em memória (JSON inteiro) incompatível com workspaces gigantes; aceitável no alvo Seed, registrado como limitação com follow-up de streaming.
