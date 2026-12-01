# Release — 132: workspaces na transação tenant

**Data**: 2026-12-01 · **Status**: proposto (tag e bump de manifests ficam com o SWE)

## SemVer

`0.17.0 → 0.18.0` — MINOR. Mudança interna no slice de workspaces: as consultas passam a executar na transação tenant com GUC local; nenhuma alteração de contrato HTTP, DTO, rota, status ou paginação. A série documental segue a convenção dos ciclos 128–131; os manifests permanecem em `0.1.0` e o bump/tag continuam sob decisão do SWE.

## Changelog

- `FR-001..FR-014` (spec `specs/132-rls-workspaces/spec.md`): `begin_tenant` nos seis handlers de `workspace.rs`, métodos `*_in_tx` em `PgWorkspaceRepository` (list/create/update/delete) e `PgRoleRepository` (find_by_id_and_organization), `reassert()` antes de `commit()` e `rollback()` em erro via `finish_tenant_tx`.
- Validação de entrada preservada por `validator` como dependência direta de `flora-api` (sem novo crate externo; lock registra apenas a aresta).
- Contrato `contract::workspace` estendido: GUC, `reassert`, ausência de vazamento pós-commit e cross-org GET/PATCH/DELETE; sem novas funções `db_` e piso `workspace=3` inalterado.
- `validate.md`/`evidence.md`/`test-roadmap.md` do ciclo 132 em `.specify/validations/132-rls-workspaces/`.
- Nenhuma migration, policy, `FORCE`, role, credencial, workflow de deploy ou proteção de branch alterada.

## Evidência de aceite

Ver `.specify/validations/132-rls-workspaces/validate.md`: fmt RC 0, clippy RC 0, 148 testes de workspace passed, 3 contratos workspace passed, gate PASS 11 legs/92 pisos, `cargo deny` RC 0 e prova RLS descartável com mutação. `[NV]`: CI remoto, ACR no head do PR, merge e promoção.

## Rollback

1. Reverter o commit `31cf7ce0a7` com `git revert` explícito, sem force-push (**NO FORCE**).
2. Se uma prova tiver aplicado policies no DB descartável: `NO FORCE` + `DISABLE ROW LEVEL SECURITY` + `DROP POLICY` — nunca em runtime/produção (ADR-0006 §4).
3. Manter os filtros `WHERE organization_id = ?`, as comparações de organização e o `WorkspaceService` para os demais consumidores: continuam sendo a fronteira primária (ADR-0005).
4. Nenhuma operação destrutiva de dados, troca de credencial, alteração de required check ou deploy faz parte do rollback.
