# Test Roadmap - 160

| # | Ação | Esperado | Superfície | Automatizável | Captura |
|---|---|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | PASS | Rust | sim | terminal |
| 2 | `cargo clippy -p flora-api --all-targets -D warnings` | PASS | Rust | sim | terminal |
| 3 | `cargo test -p flora-api --lib realtime::tests` | PASS (inclui `is_online`) | Rust | sim | terminal |
| 4 | `cargo test -p flora-tests contract::dms::db_dm_presence_reports_online_peer_and_forbids_non_participant -- --ignored --test-threads=1` | PASS | DB contract | sim | terminal |
| 5 | frontend `eslint`/`check`/`test:unit --project server`/`build` | PASS | TS/Svelte | sim | terminal |
| 6 | E2E seed-flow (presence snapshot + offline) | PASS | Browser | sim | `20-dm-presence.png` |
| 7 | PR checks head exato | required verdes | CI | sim | URL |

Rollback: reverter merge; sem schema/dependência.
