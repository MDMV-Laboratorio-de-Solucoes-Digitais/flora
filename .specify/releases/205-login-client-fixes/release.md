# Release — 205 login client suite fixes

- Slug: `205-login-client-fixes`
- SemVer (documental): PATCH — broken advisory test suite restored; dead UI branch removed; no behavior change on reachable paths.
- Changelog:
  - `test(client)`: `login-error.svelte.spec.ts` aligned to the delivered login page — setup form renders directly when the installation is empty (no first-setup click), login submit locators use `exact: true` (the SSO button also matches "Entrar"), hidden-state assertions check the setup form's absence, and the 409 path asserts the login form returns.
  - `fix(frontend)`: removed the unreachable first-setup button block from the login page (guarded by `canBootstrap` inside its own `{:else}`) and the now-unused i18n keys `auth.login.newInstall` / `auth.login.firstSetup`.
- Rollback: revert the merge commit.
- Communication: PR body; STATE/PROGRESSO notes. Follow-up recommendation (SWE decision, not in this PR): promote the Vitest `client` project into the required `frontend-build` job — it was red locally precisely because no required gate runs it.
