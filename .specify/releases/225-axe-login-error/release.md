# Release — 225 axe nas variantes ?error= do login (spec 207)

- Slug: `225-axe-login-error`
- SemVer (documental): PATCH — só teste; no bump in this PR.
- Changelog:
  - `test(e2e)` (GOV): the password-routes axe spec gains a sessionless case auditing both `/login?error=` message variants introduced by spec 213 (`session_expired` → "Sua sessão expirou. Entre novamente."; any other code → SSO-failed fallback) under WCAG 2.2 AA with zero findings required. No product code changes.
- Rollback: revert the merge commit (test-only).
- Communication: PR body (screenshots N/A — test-only change); STATE/PROGRESSO notes.
