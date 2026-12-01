# Tasks — 135-password-generator

- [x] `T-001` ([#462](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/issues/462)) Backend TDD: contrato `db_add_member_provisions_new_local_user_and_rejects_password_on_existing_user`, `AddMemberRequest` com `display_name`/`password` (`Debug` redacted), provisionamento atômico sob `TenantTx` com `409` anti-takeover em `flora-api/src/routes/rbac.rs` e lockstep `rbac: 6` (`93` total).
- [x] `T-002` ([#463](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/issues/463)) Frontend Logic TDD: `passwordGenerator.ts`, `passwordGenerator.test.ts`, `members.ts`, `roles.ts`, `pt-BR.ts`, `i18n/index.ts` e `members.test.ts`.
- [x] `T-003` ([#464](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/issues/464)) UI & E2E: `PasswordGeneratorField.svelte`, integração em `(auth)/+page.svelte` e `MemberManager.svelte`, Passo 11 E2E em `seed-flow.e2e.ts` (incl. `password/login` 200 OK e axe WCAG 2.2 AA) e capturas Before/After em Gist público.
- [x] `T-004` ([#465](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/issues/465)) SDD, Briefing de Compreensão, `AGENTS.md` consolidado, gates completos, ACR e promoção.
