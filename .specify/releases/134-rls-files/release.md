# Release — 134: files na transação tenant

**Data**: 2026-12-01 · **Status**: proposto (tag e bump de manifests ficam com o SWE)

## SemVer

`0.19.0 → 0.20.0` — MINOR na linha documental de releases (os manifests permanecem em `0.1.0` até o SWE decidir o bump/tag). Mudança interna no slice de arquivos: membership, workspace guard e operações de banco passam a executar na transação tenant; upload separa staging de storage da persistência de metadata/quota. Nenhuma alteração de contrato HTTP, DTO, rota, status, header, limite ou quota. A série documental segue a convenção dos ciclos 128–133.

## Changelog

- `FR-001..FR-014` (`specs/134-rls-files/spec.md`): `begin_tenant` nos seis handlers de arquivos, guards `ensure_user_in_org_in_tx`/`ensure_workspace_in_org_in_tx`, `finish_tenant_tx` com `reassert`/rollback.
- `FileRepository`: `find_by_id_in_tx`, `find_by_workspace_id_in_tx`, `create_with_quota_in_tx`, `soft_delete_in_tx`; quota advisory locks preservados no executor tenant.
- `FileService`: `StagedUpload`, `stage_upload`, `persist_staged_upload_in_tx`, `create_file_in_tx`, `get_file_in_tx`, `list_files_in_tx`, `delete_file_in_tx`; upload streaming fora da transação.
- Contrato `contract::files` estendido com `assert_tenant_guc_bound_and_not_leaked`; sem novas funções `db_` e piso `files=8` inalterado.
- `validate.md`/`evidence.md`/`test-roadmap.md` do ciclo 134 em `.specify/validations/134-rls-files/`.
- Nenhuma migration, policy, `FORCE`, role, credencial, workflow de deploy, required check ou frontend alterado.

## Evidência de aceite

Ver `.specify/validations/134-rls-files/validate.md`: fmt RC 0, clippy RC 0, 148 testes de workspace, 8 contratos de arquivos, gate PASS 11 legs/92, `cargo deny` RC 0, prova RLS descartável com mutação e `git diff --check` RC 0. `[NV]`: CI remoto, ACR no head do PR, merge e promoção.

## Rollback

1. Reverter o commit de código do ciclo com `git revert` explícito, sem force-push (**NO FORCE**).
2. Se uma prova tiver aplicado policies no DB descartável: `NO FORCE` + `DISABLE ROW LEVEL SECURITY` + `DROP POLICY` — nunca em runtime/produção (ADR-0006 §4).
3. Manter os filtros `WHERE organization_id = ?` e as guardas de membership/workspace: continuam sendo a fronteira primária (ADR-0005).
4. Nenhuma operação destrutiva de dados, troca de credencial, alteração de required check ou deploy faz parte do rollback.
