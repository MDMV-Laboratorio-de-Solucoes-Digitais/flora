# Release — 212 troca voluntária de senha em settings (spec 194)

- Slug: `212-settings-password`
- SemVer (documental): MINOR — novo caminho de UI sobre endpoint existente (specs 191/193); no bump in this PR.
- Changelog:
  - `feat(frontend)`: settings gains a "Senha" section for password/bootstrap sessions to rotate their local password voluntarily — the forced-change form was extracted to a shared `PasswordChangeForm` component (192 behavior unchanged) and is reused in settings with an on-page pt-BR confirmation; `AuthState` now persists the login method (`authMethod`): password/bootstrap → `'password'`, OIDC callback → `'oidc'`, legacy payloads → `null` (section hidden until next login).
  - `test(frontend)`: 5 new client cases (section visible only for password method, mismatch without network, success confirmation + cleared fields + Bearer request, method persistence) and a method assertion in the flagged-login case.
  - Real headless capture of login → forced change → org → settings → voluntary change (script versioned in validations).
- Rollback: revert the merge commit (frontend-only; additive persisted key).
- Communication: PR body; STATE/PROGRESSO notes.
