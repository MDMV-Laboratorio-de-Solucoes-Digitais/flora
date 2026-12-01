# Requirements Checklist — 135-password-generator

- [x] `FR-001` CSPRNG `crypto.getRandomValues` + *rejection sampling* duplo e formato agrupado 27 chars especificado.
- [x] `FR-002` Paridade com `PasswordService::validate_password` especificada.
- [x] `FR-003` Componente `PasswordGeneratorField.svelte` com modos `self`/`admin-provision` e WCAG 2.2 AA especificado.
- [x] `FR-004` `AddMemberRequest` com `#[serde(deny_unknown_fields)]` e `Debug` redacted especificado.
- [x] `FR-005` Provisionamento atômico em `TenantTx` e bloqueio anti-takeover `409 Conflict` especificado.
- [x] `FR-006` Lockstep `rbac: 6` (`93 total`) especificado.
