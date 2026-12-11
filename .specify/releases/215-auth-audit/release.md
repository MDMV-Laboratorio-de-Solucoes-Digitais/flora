# Release — 215 eventos de auditoria de autenticação (spec 197)

- Slug: `215-auth-audit`
- SemVer (documental): MINOR — observabilidade de eventos de segurança + campo aditivo em resposta existente; no bump in this PR.
- Changelog:
  - `feat(auth)`: structured audit events (`tracing::info!`) for the password lifecycle — `password_login_succeeded` (user_id, must_change_password), `password_login_failed` (internal reason: unknown/inactive/no-hash/wrong-password/wildcard-consumed, client still sees the uniform 401), and `password_change_completed` (user_id, revoked_sessions, was_forced). The change-password success response now also carries `revoked_sessions` (additive; existing clients ignore it). No email/password/hash is ever logged.
  - `test(contract)`: the spec-193 contract now asserts `revoked_sessions == 1` in the rotation response (no new test; `auth` floor stays 31, 161 total).
- Rollback: revert the merge commit (one additive response field; log lines removed together).
- Communication: PR body; STATE/PROGRESSO notes.
