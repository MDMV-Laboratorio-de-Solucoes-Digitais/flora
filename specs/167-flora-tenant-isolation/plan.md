# Plan - 167 flora tenant isolation

## Âncora

- Worktree: `/home/luis/.cache/opencode-wt/wt-flora-tenant`, branch `impl/flora-tenant-rls`, base `dev@24377d861` (`[EV]` local).
- Autoridade de governança: `.specify/memory/constitution.md` v1.4.0, ADR-0003 (merge por gate), ADR-0004 (roles), ADR-0005 (RLS fail-closed), ADR-0006 (rollout sem required check condicional), ADR-0008 (Zitadel deferido).
- Decisão de produto: `MDMV/.specify/assessments/zitadel-iam/decision.md` (Z05 ADAPT M2, Z08 ADOPT Cedar+RLS) + evidência `14-multi-tenancy.md` §8.
- Numeração: spec 167 (164 = wcag-e2e-settle, 166 = RP hardening em paralelo); migração `20261206000500_tenant_isolation_rls.sql` (distinta da WS1).

## Desenho

### 1. Mapa IdP ↔ tenant

- Migração `flora-core/src/migrations/sql/20261206000500_tenant_isolation_rls.sql`: `ALTER TABLE organizations ADD COLUMN idp_org_id VARCHAR(255)` + índice UNIQUE parcial (nulos múltiplos permitidos).
- `flora-core/src/models/organization.rs`: campo `Option<String>` + `with_idp_org_id`.
- `flora-core/src/repositories/organization_repository.rs` + trait: incluir a coluna em todo SELECT/INSERT e `find_by_idp_org_id` (`WHERE idp_org_id = $1`).
- `flora-api/src/routes/bootstrap.rs`: INSERT passa a gravar `idp_org_id` (nulo no bootstrap local).

### 2. Identidade → tenant (seletor ≠ prova)

- `flora-api/src/extractors/auth.rs`: `require_org` documenta e mantém a org da sessão; novo `require_member_org(&state)` que falha com 403 quando não há membership (consulta sem GUC, por `(user_id, org_id)`).
- `flora-api/src/tenant.rs`: `ensure_session_member` centraliza a prova.
- `flora-api/src/routes/org.rs`: `get_org` prova a membership e compara path × sessão **antes** de `begin_tenant`; a transação usa a org da sessão.
- `flora-api/src/routes/auth.rs`: `select_organization` verifica membership antes de abrir a transação do GUC.
- `flora-api/src/routes/websocket.rs`: handshake e revalidação periódica verificam membership além da sessão.

### 3. RLS

- Policies RESTRICTIVE `flora_tenant_isolation` + permissiva base `flora_authenticated_access` (`USING (true)`), porque só restritivas resultam em default-deny.
- `FORCE ROW LEVEL SECURITY` nas 14 tabelas (as 13 originais + `notes`, cuja policy vive na migration `20261210000001` por ordem de criação); `organizations` usa `id = GUC`; `users` usa `EXISTS (SELECT 1 FROM memberships ...)`; as demais usam `organization_id = GUC`.
- `NULLIF(current_setting('app.current_organization_id', true), '')::uuid` em `USING` e `WITH CHECK`.
- `scripts/db/bootstrap_tenant_roles.sql`: role `flora_app` `NOSUPERUSER NOBYPASSRLS`, grants e `ALTER DEFAULT PRIVILEGES`; senha nunca versionada.
- Sem mudança de connection string neste ciclo (Tier 4/ADR-0006): o runtime atual (superuser/dono) continua bypassando; a RLS passa a valer quando a role de app for ligada, após o wrapper de sessão (SECURITY DEFINER) resolver o chicken-and-egg do login.

### 4. Superfícies

- HTTP: guards centrais (`tenant.rs`) + `begin_tenant` já usados em tasks, workspaces, canais, DMs, arquivos, notificações, RBAC, busca e org.
- Busca: já roda dentro de `TenantTx` com membership; o teste cross-tenant prova o filtro.
- WebSocket: org vem da sessão; hub filtra `envelope.organization_id != org_id` (`envelope_belongs_to_org`), com teste unitário.
- Cache/fila: tópicos Valkey são `org:{id}:channel:{id}` (`channel_topic`, testado). Não existe fila de jobs (PGMQ é profile-gated e não implementado): o contrato "organization_id obrigatório + revalidação no worker" fica na spec para a primeira fila.

## Testes

Novo módulo DB contract `flora-tests/src/contract/tenant_isolation.rs` (9 testes ignorados) + perna `tenant_isolation` em `rust.yml` e `FLOORS` de `check_gate_integrity.py`. Testes de unidade não-DB em `websocket.rs`, `auth.rs` e `flora-messaging`.

Execução local: banco descartável `flora_tenant_ws2` (`createdb`), `FLORA_DATABASE__POSTGRES_URL`/`DATABASE_URL` apontando para ele; nunca o banco `flora` de desenvolvimento/produção. `CARGO_TARGET_DIR` fora do tmpfs.

## Governança

- Sem merge/push/deploy; sem credenciais; sem `.tokens/`.
- `AGENTS.md` atualizado onde diz que a RLS não tem policies ativas.
- Pisos de contrato sobem; nenhum gate é afrouxado.
