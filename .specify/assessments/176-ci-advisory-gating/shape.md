# Shape - 176

1. `rust.yml`:
   - job `changes` (checkout + `dorny/paths-filter` pinado por SHA (v4.0.3) com `id: filter`), outputs `ui`/`deps`.
   - `e2e-browser`: `needs: changes`, `if: needs.changes.outputs.ui == 'true'`; cache Bun + `--frozen-lockfile`.
   - `supply-chain-vet`: `needs: changes`, `if: needs.changes.outputs.deps == 'true'`.
   - Filtros:
     - `ui`: `apps/frontend/**`, `flora-api/**`, `flora-core/**`, `flora-tests/**`, `Cargo.toml`, `Cargo.lock`, `.github/workflows/rust.yml`, `dev-seed.sql`, `scripts/dev-smoke-session.sql`
     - `deps`: `Cargo.toml`, `Cargo.lock`, `deny.toml`, `supply-chain/**`
2. Nenhum required muda.
3. Validação: YAML parse, gate integrity, deploy contract + self-test; o próprio PR roda `changes` e os jobs condicionados (diff toca o workflow).

Blast radius: apenas jobs advisory. Rollback: reverter merge.
