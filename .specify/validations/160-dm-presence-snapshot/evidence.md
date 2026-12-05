# Evidence - 160: snapshot de presença em DM

Data: 2026-12-05. Worktree: `160-dm-presence-snapshot`, branch `feature/160-dm-presence-snapshot`.

| Passo | Ação | Saída | Status |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | após `cargo fmt --all`, `FMT_EXIT=0` | PASS |
| 2 | `cargo clippy -p flora-api --all-targets -- -D warnings` (CARGO_TARGET_DIR compartilhado) | `Finished dev profile ... EXIT=0` (warnings preexistentes de workspace/manifest) | PASS |
| 3 | `cargo test -p flora-api --lib realtime::tests` | 4 passed; 0 failed (inclui `presence_is_online_reflects_active_connections`) | PASS |
| 4 | contrato DB `db_dm_presence_reports_online_peer_and_forbids_non_participant` (FLORA_DATABASE__POSTGRES_URL/DATABASE_URL=postgres://postgres:postgres@127.0.0.1:5432/flora, --ignored --test-threads=1) | 1 passed; 0 failed | PASS |
| 5 | frontend `npm run lint` | Prettier + ESLint OK, EXIT=0 | PASS |
| 6 | frontend `npm run check` | svelte-check 0 errors 0 warnings, EXIT=0 | PASS |
| 7 | frontend `npm run test:unit -- --run --project server` | 27 files, 130 tests passed, EXIT=0 | PASS |
| 8 | frontend `npm run build` | build OK, EXIT=0 | PASS |
| 9 | `check_gate_integrity.py` | (rodando localmente; CI é autoridade) | PENDING/CI |
| 10 | E2E seed-flow (presence snapshot + offline) | a confirmar em CI (ambiente local exige stack completa) | PENDING/CI |

Observações:
- Sem schema/dependência.
- `check_gate_integrity.py` + `rust.yml` atualizados: floor `dms` 19 -> 20 pelo novo contrato.
- Rollback: reverter merge.
