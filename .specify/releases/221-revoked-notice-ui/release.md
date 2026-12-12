# Release — 221 aviso de sessões encerradas na troca de senha (spec 203)

- Slug: `221-revoked-notice-ui`
- SemVer (documental): MINOR — novo feedback de segurança sobre campo já entregue pela spec 197; no bump in this PR.
- Changelog:
  - `feat(frontend)`: on a successful password change in settings, the confirmation now reports how many other sessions were ended ("Senha alterada com sucesso. N outra(s) sessão(ões) foi(ram) encerrada(s) para sua segurança.") using the `revoked_sessions` field shipped in cycle 215; with zero/absent count the previous plain message is preserved. The forced-change page is unchanged.
  - `test`: client case with count in the settings spec; new e2e (`workspace-revoked-notice.e2e.ts`) proves the notice with a real second session revoked, screenshot versioned in `captures/` (before = cycle-212 plain success capture).
- Rollback: revert the merge commit (frontend-only; additive i18n key).
- Communication: PR body with before/after screenshots embedded (raw URLs per cycle 219); STATE/PROGRESSO notes.
