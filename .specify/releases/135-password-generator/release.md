# Release — 135: Gerador CSPRNG de Senhas Fortes e Provisionamento Local

**Data**: 2026-12-01 · **Status**: proposto (tag e bump de manifests ficam com o SWE)

## SemVer

`0.20.0 → 0.21.0` — MINOR. Adiciona gerador CSPRNG client-side (`passwordGenerator.ts` + `PasswordGeneratorField.svelte`), integração no First Seed Bootstrap e em Configurações/Membros (`MemberManager.svelte`), e provisionamento local atômico opcional (`display_name` + `password`) em `POST /api/v1/roles/members` com bloqueio anti-takeover `409 Conflict`. Sem migrations; manifests permanecem em `0.1.0`.

## Changelog

- `FR-001..FR-003` (`#463`, `#464`): `generateFloraPassword` (`crypto.getRandomValues` + *rejection sampling* duplo, ~142,9 bits), `isValidFloraPassword`, `PasswordGeneratorField.svelte`, Bootstrap `<form>` + `MemberManager.svelte`, chaves pt-BR e Passo 11 E2E (`18/18` WCAG 2.2 AA).
- `FR-004..FR-006` (`#462`, `#465`): `AddMemberRequest` com `display_name`/`password` (`Debug` redacted), `provision_new_member_user_in_tx` em `TenantTx`, contrato `db_add_member_provisions_new_local_user_and_rejects_password_on_existing_user`, lockstep `rbac: 6` (`93 total`) e consolidação de `AGENTS.md`.

## Evidência de aceite

Ver `.specify/validations/135-password-generator/validate.md` e `.specify/validations/135-password-generator/evidence.md`.

## Rollback

1. Reverter os commits do PR do ciclo `135-password-generator` em `dev` via `git revert` explícito (sem force-push).
2. `check_gate_integrity.py` e `rust.yml` retornam ao piso `rbac: 5` (`92 total`) com a reversão do lockstep.
