# Release — 207 Playwright browser cache

- Slug: `207-browser-cache`
- SemVer (documental): PATCH — CI performance only; no product change, no bump.
- Changelog:
  - `frontend-build` (ci.yml) and `e2e-browser` (rust.yml) now cache `~/.cache/ms-playwright` via `actions/cache@v4` with an identical lockfile-keyed cache key (shared entries across jobs). The `playwright install` steps remain and stay idempotent — a stale restore only falls back to downloading the missing browser revision.
- Rollback: revert the merge commit (removes the two cache steps).
- Communication: PR body; STATE/PROGRESSO notes.
