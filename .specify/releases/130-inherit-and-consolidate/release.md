# Release — 130: herança e consolidação do workspace

**Data**: 2026-11-30 · **Status**: proposto (tag e bump de manifests ficam com o SWE)

## SemVer

`0.16.0 → 0.16.1` — PATCH. Consolidação interna e documental sem alteração de contratos HTTP, DTOs, status codes ou esquema SQL: unifica o uso de uma única `TenantTx` por requisição nos handlers de `notifications.rs`, reconcilia `main` em `dev`, aplica a atualização do Spec Kit v1.4.3, preenche `specs/128-rls-tenant-guards/spec.md`, alinha `AGENTS.md` aos 92 contratos do gate e consolida os ledgers históricos.

## Changelog

- **Merge PR `#452`**: ciclo 129 (`feature/129-rls-notifications`) integrado em `dev` e worktree desmontada.
- **Reconciliação `main → dev`**: `github/main@45c2ce0de8` mesclado em `chore/130-inherit-and-consolidate` (requer `--merge` no PR para preservar ancestralidade).
- **Spec Kit v1.4.3**: cherry-pick de `aa7be315b8` (`chore/speckit-1.4.3-upgrade`).
- **Notifications `TenantTx` única**: `require_org_uuid` + `ensure_member_in_tx` na mesma transação das queries (`flora-api/src/routes/notifications.rs`, fecha ACR A2 do PR `#452`).
- **Higiene SDD & Governança**: `specs/128-rls-tenant-guards/spec.md` preenchido (fecha ACR P3 do PR `#451`), `AGENTS.md` atualizado para 92 contratos (`tasks 7`), `docs/PROGRESSO.md` e `.specify/memory/STATE.md` preservados e atualizados.
- Nenhuma migration, policy RLS, `FORCE`, role, credencial, workflow de deploy ou proteção de branch foi alterada.

## Evidência de aceite

Ver `.specify/validations/130-inherit-and-consolidate/validate.md`: `notifications` `6/6`, `tasks` `7/7` em PostgreSQL 18 descartável, `fmt`/`clippy`/`deny`/`cargo test --workspace` (`148/148`), `check_gate_integrity.py --remote` (`PASS`, 11 legs / 92 pisos), `check_deploy_workflows.py` (`PASS`) e frontend (`check`/`lint`/`test:unit`/`build`) `exit 0`.

## Rollback

Reverter o merge commit do PR 130 em `dev` com `git revert -m 1 <merge_sha>`; nenhuma migration ou policy em runtime foi alterada.

## Comunicação

Promoção `dev → main` e tag `v0.16.1` permanecem decisões humanas/SWE.
