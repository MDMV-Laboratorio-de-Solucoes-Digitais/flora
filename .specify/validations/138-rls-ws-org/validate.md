# Validação R4 — ciclo 138: Fechamento Fase 0 RLS

- **Status**: PASS local; `[NV]` CI remoto no head do PR, ACR independente e promoção `dev -> main`.
- **Fechamento `RLS-01` Fase 0**: 100% das rotas tenant-scoped (`channels`, `tasks`, `workspaces`, `notifications`, `search`, `files`, `rbac`, `hitl`, `org`, `websocket` e `auth::select_organization`) executam em `TenantTx` com `app.current_organization_id` vinculado e sem vazamento pós-commit.
