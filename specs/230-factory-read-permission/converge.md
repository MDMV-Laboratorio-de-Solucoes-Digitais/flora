# Converge — 230-factory-read-permission (append-only)

## 2026-12-28 — implementação

- `Permission::FactoryRead` adicionado no core (Display/FromStr `factory:read`, alias `FactoryRead`, `ALL`), migration de backfill para builtin Admin, seed atualizado, TS/UI/proxy migrados para `factory:read`/`*`.
- Testes: Rust role (canônico/legado/negativa org:admin), frontend permissions, server factory-jobs authz; roteiro/evidência em `.specify/validations/230-factory-read-permission/`.
- Limites: papéis customizados que usavam apenas `org:admin` precisam receber `factory:read` (mudança intencional de least privilege); sem alteração visual/UX para Admin.

## 2026-12-28 — fechamento local

- Validação completa local: Rust fmt/test/clippy/workspace, DB contract RBAC 7/7 (wildcard 28 permissões + legacy `FactoryRead`), migração local idempotente (`UPDATE 1` → `UPDATE 0`), Vitest server 39/203, svelte-check 0 erros, build adapter-node, Playwright E2E 2 testes + 2 capturas 1400×900, scripts CI e `cargo deny`.
- Ajustes derivados da revisão local: `ROLE_PERMISSION_OPTIONS`/`roles.test.ts` com 28 opções, papel default Owner do `RbacService` com `Permission::FactoryRead`, contrato DB com conjunto canônico de 28 e legado `FactoryRead`, copy 403 genérica de permissão.
- Limites: suíte `eslint .` completa fica para o CI; promoção #996 e deploy seguem Tier 4/SWE; hub real e PG de produção ≥18.7 permanecem `[NV]`.
