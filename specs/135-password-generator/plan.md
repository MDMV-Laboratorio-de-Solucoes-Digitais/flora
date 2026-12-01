# Implementation Plan: 135-password-generator

## Architecture & Slices
1. **Fatia 1 — Backend (`[135][T-001]`, #462):**
   - `flora-tests/src/contract/rbac.rs`: adicionar `db_add_member_provisions_new_local_user_and_rejects_password_on_existing_user` (RED → GREEN).
   - `flora-api/src/routes/rbac.rs`: estender `AddMemberRequest` com `display_name` e `password` (implementar `fmt::Debug` manual redigindo `password`), extrair helper `provision_new_member_user_in_tx` usando `begin_tenant` + `PasswordService::hash` + verificação anti-takeover `409` + inserção atômica de `users` e `memberships`.
   - Lockstep: `scripts/ci/check_gate_integrity.py` (`"rbac": 6`), `.github/workflows/rust.yml` (`run_leg rbac ... 6`), `AGENTS.md` (`rbac 6`, `93`).
2. **Fatia 2 — Frontend Logic & i18n (`[135][T-002]`, #463):**
   - `apps/frontend/tests/unit/passwordGenerator.test.ts` + `apps/frontend/tests/unit/members.test.ts` (RED → GREEN).
   - `apps/frontend/src/lib/utils/passwordGenerator.ts`, `src/lib/i18n/pt-BR.ts`, `src/lib/i18n/index.ts`, `src/lib/utils/members.ts`, `src/lib/api/roles.ts`.
3. **Fatia 3 — UI, Integrations & E2E (`[135][T-003]`, #464):**
   - `apps/frontend/src/lib/components/auth/PasswordGeneratorField.svelte` (Svelte 5 Runes, `@lucide/svelte`).
   - `apps/frontend/src/routes/(auth)/+page.svelte` (Bootstrap `<form>` + `PasswordGeneratorField mode="self"`).
   - `apps/frontend/src/lib/components/rbac/MemberManager.svelte` (checkbox `#member-create-account` + `#member-display-name` + `PasswordGeneratorField mode="admin-provision"`).
   - `apps/frontend/tests/e2e/seed-flow.e2e.ts` (Passo 11 + `password/login` 200 OK + axe WCAG 2.2 AA).
4. **Fatia 4 — SDD, Briefing & Promotion (`[135][T-004]`, #465):**
   - Capturas Before/After em Gist público, `converge.md`, Briefing de Compreensão, `validate.md`, `release.md` (`0.19.0 -> 0.20.0`), ledgers e PRs.
