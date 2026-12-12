# Release — 214 axe nas rotas de senha (spec 196)

- Slug: `214-password-axe`
- SemVer (documental): PATCH — cobertura de teste (nenhuma mudança de produto); no bump in this PR.
- Changelog:
  - `test(e2e)`: new `password-routes-a11y.e2e.ts` brings the two password surfaces into the existing axe WCAG 2.2 AA gate — the forced `/change-password` page (whole-page scan with the pending-change flag arranged in the minted storage state) and the settings "Senha" section (scan scoped to the section, with `authMethod` arranged). Both surfaces audit clean (zero findings in the local run); the helpers mirror the seed-flow settle/summarize/annotation pattern. Closes the a11y `[NV]` carried since cycles 210/212/213 — the gate existed but the minted session hid these surfaces from it.
- Rollback: revert the merge commit (test-only).
- Communication: PR body; STATE/PROGRESSO notes.
