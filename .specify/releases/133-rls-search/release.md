# Release — 133: busca na transação tenant

**Data**: 2026-12-01 · **Status**: proposto (tag e bump de manifests ficam com o SWE)

## SemVer

`0.18.0 → 0.19.0` — MINOR. Mudança interna no slice de busca: as consultas FTS passam a executar na transação tenant com GUC local; nenhuma alteração de contrato HTTP, DTO, rota, status, limite, normalização de tipos ou paginação. A série documental segue a convenção dos ciclos 128–132; os manifests permanecem em `0.1.0` e o bump/tag continuam sob decisão do SWE.

## Changelog

- `FR-001..FR-014` (spec `specs/133-rls-search/spec.md`): `begin_tenant` no handler de `/api/v1/search`, `search_pg(&mut PgConnection)`, guarda de associação `find_by_user_and_organization_in_tx`, `reassert()` antes de `commit()` e `rollback()` em erro via `finish_tenant_tx`.
- Contrato `contract::search` estendido com helper `assert_tenant_guc_bound_and_not_leaked` (GUC, `reassert`, drenagem de conexões ociosas); sem novas funções `db_` e piso `search=8` inalterado.
- `validate.md`/`evidence.md`/`test-roadmap.md` do ciclo 133 em `.specify/validations/133-rls-search/`.
- Nenhuma migration, policy, `FORCE`, role, credencial, workflow de deploy ou proteção de branch alterada.

## Evidência de aceite

Ver `.specify/validations/133-rls-search/validate.md`: fmt RC 0, clippy RC 0, 148 testes de workspace passed, 8 contratos search passed, gate PASS 11 legs/92 pisos, `cargo deny` RC 0 e prova RLS descartável com mutação. `[NV]`: CI remoto, ACR no head do PR, merge e promoção.

## Rollback

1. Reverter o commit `a68ee3f1ec` com `git revert` explícito, sem force-push (**NO FORCE**).
2. Se uma prova tiver aplicado policies no DB descartável: `NO FORCE` + `DISABLE ROW LEVEL SECURITY` + `DROP POLICY` — nunca em runtime/produção (ADR-0006 §4).
3. Manter os filtros `WHERE organization_id = ?` da aplicação e a guarda de associação: continuam sendo a fronteira primária (ADR-0005).
4. Nenhuma operação destrutiva de dados, troca de credencial, alteração de required check ou deploy faz parte do rollback.
