# Release — 220 axe do login público e do dark mode (spec 202)

- Slug: `220-login-dark-axe`
- SemVer (documental): PATCH — cobertura de teste (nenhuma mudança de produto); no bump in this PR.
- Changelog:
  - `test(e2e)`: `password-routes-a11y.e2e.ts` gains three cases — the public `/login` page audited in a sessionless browser context, and dark-mode audits of the forced-change page and the settings Senha section (via the seed-flow's `enableDarkMode` pattern). All five surfaces audit clean (zero WCAG 2.2 AA findings locally). Closes the coverage `[NV]`s carried since cycles 214/218.
- Rollback: revert the merge commit (test-only).
- Communication: PR body; STATE/PROGRESSO notes. (No UI surface changes in this PR — screenshots N/A per the cycle-218 rule.)
