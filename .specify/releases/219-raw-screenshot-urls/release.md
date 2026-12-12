# Release — 219 URLs raw obrigatórias nos embeds de screenshot (spec 201)

- Slug: `219-raw-screenshot-urls`
- SemVer (documental): PATCH — convenção documental; no bump in this PR.
- Changelog:
  - `docs(agents)`: the mandatory before/after screenshot rule (cycle 218) now prescribes absolute `raw.githubusercontent.com/<owner>/<repo>/<head-branch>/<path>` embeds and explicitly forbids `blob/<branch>/…` URLs, which serve `text/html` and render as broken images (404s observed in #819; all live embeds in #819/#820 and comments on #795/#804/#807/#817 were migrated and verified `200 image/png`).
- Rollback: revert the merge commit (one bullet sentence).
- Communication: PR body (with the 217 pair embedded via raw URLs as live proof); STATE/PROGRESSO notes.
