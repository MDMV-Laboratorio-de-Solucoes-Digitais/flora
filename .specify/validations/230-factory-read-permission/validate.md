# Validate — 230-factory-read-permission (R4)

- **Data:** 2026-12-28 · **Status:** APROVADO
- **Spec/plan/tasks/analyze/converge:** `specs/230-factory-read-permission/*`
- **Roteiro/evidência:** `.specify/validations/230-factory-read-permission/{test-roadmap,evidence}.md`

| Critério | Evidência | Resultado |
|---|---|---|
| FR-001 enum/display/fromstr/alias/ALL | `cargo test -p flora-core models::role` 7 passed; `db_my_role_permissions_canonicalizes_and_isolates` com wildcard 28 + legacy | PASS |
| FR-002 migration backfill idempotente Admin | `psql -1 -f migration` `UPDATE 1` e repetição `UPDATE 0`; guarda `jsonb_typeof`/`?` | PASS |
| FR-003 seed Admin com `factory:read` | diff `dev-seed.sql` + consulta DB local | PASS |
| FR-004 proxy exige `factory:read`/`*`; nega `org:admin` isolado | Vitest server 203 passed + E2E 403 | PASS |
| FR-005 sidebar por `factory:read` + editor de papéis aceita a permissão | `roles.ts` 28 opções; E2E mostra/oculta link | PASS |
| FR-006 determinismo/segurança | testes sem rede/segredo; clippy/fmt/build/scripts PASS; CI/ACR remoto no head | PASS |

**R4 APROVADO** para release documental e PR em `dev`. Lacuna `[NV]`: CI remoto e ACR no head exato; suíte `eslint .` completa fica para o CI.
