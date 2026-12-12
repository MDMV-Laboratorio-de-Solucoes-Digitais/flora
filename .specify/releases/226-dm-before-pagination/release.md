# Release — 226 paginação backward de DMs (spec 208)

- Slug: `226-dm-before-pagination`
- SemVer (documental): MINOR — parâmetro opcional novo na listagem de DMs; no bump in this PR.
- Changelog:
  - `feat(dms)`: `GET /api/v1/dms/{conversation_id}/messages` accepts an exclusive `before=<uuidv7>` cursor mirroring `after`: up to `limit` messages immediately before the cursor, ascending. Invalid cursor ⇒ 422 (`field=before`); `before`+`after` together ⇒ 422, rejected before the tenant transaction opens. Default listing (latest N) and `after` behavior unchanged; same participant guard (403) and `TenantTx` path. No migration.
  - `feat(frontend)`: the DM page gains a "Carregar mensagens antigas" button (pt-BR `dms.loadOlder`) shown only when the initial page came back full; clicking fetches the page before the first visible message, prepends deduplicated by id, restores the scroll position and hides itself at the start of history.
  - `test`: new DB contract `db_dm_before_pagination_walks_backwards` (backward walk, exhausted page, both 422s, non-participant 403) with the `dms` floor raised 24→25 in lockstep; new `prependDmMessages` unit case. Before/after screenshots versioned under `validations/226-dm-before-pagination/captures/`.
- Rollback: revert the merge commit (additive query param + one repository method; no schema/data change).
- Communication: PR body with embedded before/after PNGs (raw URLs); STATE/PROGRESSO notes.
