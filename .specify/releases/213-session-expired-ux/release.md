# Release — 213 401 de sessão expirada no form de senha (spec 195)

- Slug: `213-session-expired-ux`
- SemVer (documental): PATCH — correção de mapeamento de erro no form compartilhado; no bump in this PR.
- Changelog:
  - `fix(frontend)`: a session-invalid 401 from the auth extractor (plain-text rejection) no longer masquerades as "wrong current password" in `PasswordChangeForm` — the form now discriminates by the backend error code (`invalid_credentials` from the handler keeps the current message and field focus; any other 401 logs the local session out and returns to `/login?error=session_expired`, which now shows "Sua sessão expirou. Entre novamente."). Closes the recurring advisory from reviews #798/#801/#804. Behavior preserved: credential-401, 422, and client validations unchanged; no backend change.
  - `test(frontend)`: 3 new client cases (extractor-style plain-text 401 on forced page and settings section; expired-session message on login via query param), with the existing wrong-credential test untouched as regression proof.
- Rollback: revert the merge commit (frontend-only).
- Communication: PR body; STATE/PROGRESSO notes.
