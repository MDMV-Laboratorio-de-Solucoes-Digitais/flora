# Plan: `factory:read` granular

- **Rust**: adicionar `Permission::FactoryRead` (enum, `Display`, `FromStr`, `legacy_permission_name`, `ALL`) em `flora-core/src/models/role.rs`; proptests existentes cobrem roundtrip/negativa.
- **DB**: nova migration append-only `20261228000001_factory_read_permission.sql` com UPDATE idempotente em `roles` builtin Admin com `jsonb_typeof = array` e sem `factory:read`/`FactoryRead`.
- **Seed**: `dev-seed.sql` inclui `"factory:read"` no Admin.
- **Frontend**: `Permission` TS + alias `FactoryRead` em `src/lib/utils/permissions.ts`; sidebar usa `permissionStore.has('factory:read')`; proxy server-side exige `factory:read` ou `*`.
- **Gate**: Rust fmt/clippy/test; migration exercitada no `db-tests` (migra + seed); Vitest server/browser; check/lint/build; CI `rust-gate`/`ci-gate`.
- **Sem** mudança de schema (JSONB existente), sem nova dependência, sem segredo, sem alteração de RLS.
