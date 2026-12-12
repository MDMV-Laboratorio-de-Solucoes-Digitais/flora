# Release — 218 screenshots antes/depois obrigatórios em PRs de UI (spec 200)

- Slug: `218-pr-screenshots`
- SemVer (documental): PATCH — evidência/convenção (sem mudança de produto); no bump in this PR.
- Changelog:
  - `docs(evidence)`: versioned before/after screenshot pairs for the recent UI cycles — 210 (login → forced change → select-org), 212 (settings without/with the Senha section + success), 213 (login vs expired-session message), 217 (tasks header on the pre-217 build vs the JSON import result) — under each cycle's `.specify/validations/<slug>/captures/`. New captures were taken from the real running app (current build and a pre-217 build for the 217 "before"); "after" images reuse the original cycle captures.
  - `docs(agents)`: UI/UX/design PRs must now embed before/after screenshots in the PR body with versioned PNG files — local-only `/tmp` evidence no longer counts (operator rule).
- Rollback: revert the merge commit (docs/PNGs only).
- Communication: PR body with embedded pairs; comments on #795/#804/#807/#817 after merge; STATE/PROGRESSO notes.
