# Release record — 215 Coolify pull-only guarantee

## Changelog
- Deploy workflows gain registry layer cache (`cache-from`/`cache-to` `:buildcache`, `mode=max`) on the GitHub-side image builds — warm rebuilds instead of two cold compiles per push.
- Dockerfiles gain BuildKit cache mounts (Cargo registry+target with copy-out-of-mount; npm cache), so repeat builds reuse dependency and compilation artifacts on any BuildKit builder.
- Runbook gains the per-app pull-only audit table (NC-3) with the operator decision rule; live Coolify configuration remains `[NV]` until filled.

## SemVer
Build/deploy performance improvement with no published interface change → **PATCH** proposed at tag time. No version bump in this PR (tag act remains the SWE's, B6).

## Rollback
Remove the `cache-from/to` lines and mounts (verbatim previous workflows/Dockerfiles). Cache refs in GHCR (`:buildcache` tags) are inert if unreferenced. No data migration involved.

## Communication
Operator-facing: the activation/audit procedure lives in `docs/governance/deploy-coolify-cloudflare.md` §3 (audit table). Nothing here changes secrets, tags, gate-proof, or Coolify configuration by itself.
