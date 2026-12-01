# Research — 135: Gerador de Senhas Fortes e Provisionamento Local

- **Documento completo:** `docs/research/2026-12-01-135-password-generator-multilingual-assessment.md`
- **Cobertura idiomática:** EN (NIST SP 800-63B-4, OWASP, W3C WebCrypto, WCAG 2.2 AA, GOV.UK), DE (BSI TR-02102-1 / ORP.4), FR (ANSSI-PG-078 v2.0), ES (CCN-CERT / INCIBE), JA (IPA / NISC), PT-BR (CERT.br).
- **Evidência local verificada:**
  - `flora-core/src/services/password_service.rs`: `MIN_PASSWORD_LENGTH = 15`, `MAX_PASSWORD_LENGTH = 1024`, Argon2id.
  - `flora-core/src/utils/validation.rs`: exige maiúscula, minúscula, dígito ASCII e símbolo em `!@#$%^&*()_+-=[]{}|;:,.<>?`.
  - `flora-api/src/routes/rbac.rs`: `AddMemberRequest` atualmente só aceita `email` + `role_id` (`#[serde(deny_unknown_fields)]`).
  - `apps/frontend/src/routes/(auth)/+page.svelte`: Bootstrap usa `<Input id="adminPassword" type="password" minlength={15} />` sem `<form>`.
  - `apps/frontend/src/lib/components/rbac/MemberManager.svelte`: só adiciona usuário já existente.
