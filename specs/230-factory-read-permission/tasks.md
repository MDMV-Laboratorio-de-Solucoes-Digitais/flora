# Tasks: `factory:read` granular

- [x] T001 Rust: `FactoryRead` no enum, Display/FromStr, alias legado e `Permission::ALL` + testes em `role.rs`
- [x] T002 DB: migration `20261228000001_factory_read_permission.sql` com backfill idempotente do builtin Admin
- [x] T003 Seed: `dev-seed.sql` inclui `factory:read` no Admin
- [x] T004 Frontend: tipo/alias `factory:read`/`FactoryRead` e gate da sidebar por `factory:read`
- [x] T005 Proxy: `/api/factory-jobs` exige `factory:read` ou `*` (org:admin isolado negado) + testes server
- [x] T006 Validação: roteiro/evidência/validate/release, kit visual MDMV, PR em dev, ACR e CI verde
