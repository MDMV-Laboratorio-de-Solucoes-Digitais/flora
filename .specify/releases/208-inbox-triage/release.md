# Release — 208 INBOX triage + MWG color-scheme sync

- Slug: `208-inbox-triage`
- SemVer (documental): PATCH — theme meta sync fix; INBOX dispositions are documentation.
- Changelog:
  - `fix(frontend)`: the inline theme script in `app.html` and the runtime theme utilities (`theme.ts`) now also set `<meta name="color-scheme">` to the resolved `dark`/`light`, keeping native UI (scrollbars, form controls) in sync with the chosen theme. Re-running the pinned MWG `legacy-scan` drops from 1 finding (dark-mode-toggle) to 0.
  - `docs(inbox)`: dispositions appended to the three local INBOX files (MWG resolved; CI repagination executed except the Tier-4 aggregator; interagentes corrections resolved — D15/D11/ADR-0008), and a consolidated triage/delegation note filed in MDMV-Autonoma's INBOX covering its 13 `flora-*` notes (closed by evidence/supersession, reaffirmed Tier-4s, RT-004b, and `must_change_password` as a future assessed candidate).
- Rollback: revert the merge commit (theme sync is additive; dispositions revert with it).
- Communication: PR body; STATE/PROGRESSO notes; delegation file in MDMV-Autonoma (untracked there by design — that repo versions its own INBOX intake).
