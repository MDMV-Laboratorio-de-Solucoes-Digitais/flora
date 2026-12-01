# Release — 131: canais e mensagens na transação tenant

**Data**: 2026-12-01 · **Status**: proposto (tag e bump de manifests ficam com o SWE)

## SemVer

`0.16.1 → 0.17.0` — MINOR. Mudança interna no slice de canais/mensagens: as consultas passam a executar na transação tenant com GUC local; nenhuma alteração de contrato HTTP, DTO, rota, status ou paginação. A série de release documental segue a convenção dos ciclos 128–130; os manifests permanecem em `0.1.0` e o bump/tag continuam sob decisão do SWE.

## Changelog

- `FR-001..FR-014` (spec `specs/131-rls-channels/spec.md`): `begin_tenant` nos seis handlers de `channels.rs`, métodos `*_in_tx` em `PgChannelRepository`/`PgMessageRepository`/`PgNotificationRepository`, `reassert()` antes de `commit()` e `rollback()` em erro via `finish_tenant_tx`.
- Notificação de resposta de `post_message` em transação tenant própria, best-effort após o commit, com `tracing::warn` em falha (201 preservado).
- Contrato `db_cross_org_channel_access_forbidden` estendido: GUC vinculado, `reassert` e ausência de vazamento pós-commit; sem novas funções `db_` e piso `messaging=5` inalterado.
- `validate.md`/`evidence.md`/`test-roadmap.md` do ciclo 131 em `.specify/validations/131-rls-channels/`.
- Nenhuma migration, policy, `FORCE`, role, credencial, workflow de deploy ou proteção de branch alterada.

## Evidência de aceite

Ver `.specify/validations/131-rls-channels/validate.md`: fmt RC 0, clippy RC 0, `cargo test --workspace` RC 0, 5 contratos messaging passed, gate PASS 11 legs/92 pisos, `cargo deny` RC 0, frontend inalterado RC 0 e prova RLS descartável com mutação. `[NV]`: CI remoto, ACR no head do PR e promoção.

## Rollback

1. Reverter o commit `584ea9251d` com `git revert` explícito, sem force-push (**NO FORCE**).
2. Se uma prova tiver aplicado policies no DB descartável: `NO FORCE` + `DISABLE ROW LEVEL SECURITY` + `DROP POLICY` — nunca em runtime/produção (ADR-0006 §4).
3. Manter os filtros `WHERE organization_id = ?` e as comparações de organização da aplicação: continuam sendo a fronteira primária de isolamento (ADR-0005).
4. Nenhuma operação destrutiva de dados, troca de credencial, alteração de required check ou deploy faz parte do rollback.
