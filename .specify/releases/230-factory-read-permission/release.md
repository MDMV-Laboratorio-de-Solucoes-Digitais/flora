# Release — 230-factory-read-permission

- **Slug:** `230-factory-read-permission`
- **SemVer (documental):** MINOR — nova permissão granular RBAC (`factory:read`), backfill de Admin builtin e gate server-side/UI; sem bump de versão neste PR.
- **Changelog (FR → entrega):**
  - **FR-001** `feat(rbac)`: `Permission::FactoryRead` (`factory:read`, alias legado `FactoryRead`) em enum, Display/FromStr, `legacy_permission_name`, `Permission::ALL` e papel default Owner do `RbacService`.
  - **FR-002/003** `feat(db/seed)`: migration append-only `20261228000001_factory_read_permission.sql` adiciona `factory:read` ao builtin `Admin` existente (idempotente, sem schema novo); `dev-seed.sql` inclui a permissão.
  - **FR-004** `fix(factory)`: proxy `/api/factory-jobs` exige `factory:read` ou `*`; `org:admin` isolado deixa de ser atalho (least privilege/NC-3); mensagem 403 atualizada em pt-BR.
  - **FR-005** `feat(frontend)`: tipo/alias TS em `permissions.ts`; opção `factory:read` no editor de papéis (`ROLE_PERMISSION_OPTIONS` 28); sidebar exibe Fábrica apenas com `factory:read`.
  - **FR-006** `test`: Rust role 7 passed; DB contract RBAC 7 passed; Vitest server 39/203; E2E+2 capturas 1400×900; check/build/scripts/deny PASS.
- **Fora do escopo:** novo papel SWE builtin, mudança de schema/RLS, deploy/main (Tier 4), bump de PostgreSQL/Node.
- **Rollback:** reverter commit da branch; migration aditiva pode permanecer (permissão extra inofensiva) ou ser revertida por nova migration; papéis customizados que perderam acesso só com `org:admin` devem receber `factory:read`. Admin builtin preservado pelo backfill/seed/wildcard.
- **Comunicação:** PR body com kit visual MDMV, roteiro/evidência e screenshots reais; nota append-only em `converge.md`/`STATE.md`/`ROADMAP.md`/`OBJETIVO.md`.
