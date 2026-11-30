# Release — 129: notificações na transação tenant

**Data**: 2026-11-30 · **Status**: proposto (tag e bump de manifests ficam com o SWE)

## SemVer

`0.15.0 → 0.16.0` — MINOR. Mudança interna no slice de notificações: consultas passam a executar na transação tenant com GUC local; nenhuma alteração de contrato HTTP, DTO ou paginação.

## Changelog

- `FR-001..FR-011` (spec `specs/129-rls-notifications/spec.md`): `begin_tenant` como primeira operação nos quatro handlers, `ensure_user_in_org_in_tx`, funções `*_in_tx` em `PgNotificationRepository`, `reassert()` antes de `commit()` e `rollback()` com erro preservado.
- Contrato DB `db_notifications_org_scoped_target_url_and_read_all` estendido com dois tenants concretos e checagem GUC-aware; piso `notifications=6` inalterado.
- `validate.md`/`evidence.md`/`test-roadmap.md` do ciclo 129 em `.specify/validations/129-rls-notifications/`.
- Nenhuma migration, policy, `FORCE`, role, credencial, workflow de deploy ou proteção de branch alterada.

## Evidência de aceite

Ver `.specify/validations/129-rls-notifications/validate.md`: fmt RC 0, clippy RC 0, 6 contratos DB passed, gate PASS 11 legs/92 pisos, diff-check RC 0. `[NV]`: CI remoto e ACR no head do PR.

## Rollback

Reverter os commits do incremento 129 em `dev` com commit reverso explícito. RLS permanece inerte em runtime, portanto nenhum DDL precisa ser desfeito. Se a Fase 4 precisar de rollback no futuro: `NO FORCE`, `DISABLE ROW LEVEL SECURITY`, `DROP POLICY`, manter os filtros `WHERE organization_id = ?`, sem dado destrutivo.

## Comunicação

Promoção `dev→main` e tag `v0.16.0` são decisões do SWE. Nenhum agente mesclou `main`, publicou tag, disparou deploy ou alterou proteção.
