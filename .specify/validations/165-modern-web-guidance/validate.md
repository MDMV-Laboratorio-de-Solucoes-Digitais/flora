# Validate - 165

Veredito: approve (local gates verdes; CI remota no head do PR antes do merge).

- FR-001 (pin MWG + lockfile) -> T001, skill com 215 arquivos instalada; lockfile v1 com apenas a entrada MWG, hash `cfe7f24e…` (S0/S1). Restauro em checkout limpo: [NV] (mecanismo `experimental_install` evidenciado no HQ).
- FR-002 (telemetria off) -> T002, env no job `frontend-build` do `ci.yml` + documentado no AGENTS de frontend (CI remota confirma no merge).
- FR-003/004 (engines/browserslist/PM) -> T002, `package.json` + AGENTS de frontend; build Docker `npm ci` inalterado e documentado.
- FR-005 (color-scheme) -> T003, meta + `:root`/`.dark`; seed-flow local PASS com 23/23 audits (S4), incluindo dark/light.
- FR-006 (scan pinado) -> T004, `modern-web-guidance@1.0.3` exit 0, 1 achado triado como falso positivo pós-fix pela própria rubrica `dropWhen` (S3).
- FR-007 (gates) -> S2 + S5.

Sem mudança de runtime Rust. Rollback: reverter merge (skill/lockfile removíveis, `.gitignore` volta ao estado anterior).
