# Factory-jobs authz spike (T003)

**Data**: 2026-12-27 · **Escopo**: mapear sessão/permissão Flora para a rota
server-side `GET /api/factory-jobs` antes de implementar T004/T005/T006.

## Achados verificados no checkout `dev@71604332d`

- Rotas protegidas exigem `AuthExtractor` por handler e guards de tenant em
  `flora-api/src/tenant.rs:207-228` (`ensure_any_permission_in_tx` → 403
  `Forbidden`); o mapa de rotas está em `flora-api/src/routes/mod.rs:32-68`.
- Não existe `/api/v1/auth/me`. O endpoint equivalente para o próprio papel é
  `GET /api/v1/roles/me` (`flora-api/src/routes/rbac.rs:36-37,204-210,225-249`),
  que retorna `{role_id, role_name, permissions}`; qualquer membro lê o próprio
  papel e as permissões são canônicas (ou wildcard `*`), com aliases legados
  normalizados (`rbac.rs:177-200`).
- O frontend já consome `/api/v1/roles/me` em
  `apps/frontend/src/lib/api/permissions.ts:5-7` e normaliza via
  `toMyPermissions`/`normalizePermissions` (`src/lib/utils/permissions.ts:76-110`).
- `Permission` em `flora-core/src/models/role.rs:116-180` e o espelho TS
  `src/lib/utils/permissions.ts:2-29` têm 27 permissões; não existe `factory:read`
  nem papel SWE separado no `dev-seed.sql:76-148` (apenas Admin/Member/Viewer).
- O hub `mdmv-dark-factory` expõe `GET /factory/jobs` com
  `Authorization: Bearer <FACTORY_API_TOKEN>` fail-closed
  (`scripts/ops/factory_jobs_api.py:76-107`,
  `scripts/ops/factory_health_server.py:106-125,161,199-203`), contrato
  `factory-jobs/1` em `docs/architecture/factory-jobs-api.md:1-61`.

## Decisão para o v1 (SWE-only, sem mudança em Rust)

A rota SvelteKit `+server.ts` valida o Bearer do usuário diretamente contra
`<FLORA_FACTORY__API_URL>/api/v1/roles/me`, normaliza as permissões com o mesmo
mapa do cliente e exige `org:admin` ou `*`. O papel Admin semeado tem
`OrganizationAdmin`/`*`, então o operador SWE entra com o admin da organização;
`Member`/`Viewer` recebem 403 sem que qualquer dado do hub seja buscado. Sem
Bearer, resposta inválida ou qualquer falha de sessão/permissão: 401/403/503
sanitizado, sem detalhe interno, sem `last_error`, nota ou token.

O token do hub (`FLORA_FACTORY__HUB_TOKEN`) e a URL
(`FLORA_FACTORY__HUB_URL`) vivem apenas no ambiente do servidor. O browser
chama a rota same-origin `/api/factory-jobs`; nunca fala com o hub diretamente.

## Riscos e follow-up

- `org:admin` é mais amplo que um papel SWE dedicado. A condição NC-3 pede
  autorização server-side explícita; `factory:read` granular fica registrada
  como follow-up de produto/RBAC (exigiria enum Rust + espelho TS + seed) e não
  bloqueia o v1 read-only.
- O endpointhub ainda pode não estar implantado no ambiente do operador
  (`[NV]`); a rota responde 503 explícito e a UI oferece retry, nunca uma fila
  vazia enganosa.


## Atualização 2026-12-28 (spec 230)

A rota `/api/factory-jobs` e a entrada da sidebar passam a exigir a permissão
granular `factory:read` (ou `*`). `org:admin` sozinho deixa de conceder acesso;
a migração `20261228000001_factory_read_permission.sql` faz backfill da
permissão nos papéis builtin `Admin` existentes e `dev-seed.sql` já a inclui.
Assim um papel dedicado pode receber `factory:read` sem receber administração
total da organização.
