# Plan — 183

1. Backend `flora-api/src/routes/rbac.rs`: rota `/me` ANTES de `/{id}`
   (ordem importa no axum), handler na tx do tenant com guarda
   membership-only: membership do chamador -> papel -> canonicalização
   (`*` -> todos os Permission do enum; legado via mapa inverso do
   `has_permission`; desconhecido descartado). Contrato em `contract/rbac.rs`.
2. Frontend: `utils/permissions.ts` (hasPermission + normalização
   defensiva com aliases legados), `state/PermissionStore.svelte.ts`
   (load/clear por contexto de org, padrão RoleStore), `api/roles.ts`
   `fetchMyPermissions`, wiring no layout `(app)` e limpeza em
   AuthState (org switch/logout).
3. Ocultar affordances nas páginas tasks/notes/channels/files.
4. Floors rbac 7/total 136; testes unitários do helper; gates locais.
