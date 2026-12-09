# Test Roadmap — 184 DM permissions

Scope: FR-001..FR-007. Surfaces: HTTP (contratos DB) + UI (unit/build; E2E visual [NV] se não executado).

## Passos

1. Gates: fmt/clippy (api+tests), `check_gate_integrity.py` (dms 24, total 137), frontend check/lint/Vitest server/build. automatizável: sim.
2. `cargo test -p flora-tests contract::dms -- --ignored --test-threads=1` em PG18 descartável — novo contrato de negação + suíte completa verde. automatizável: sim.
3. Regressões: notifications/search/websocket/tasks/notes verdes. automatizável: sim.
4. Remoto: 4 required SUCCESS no head + ACR independente; advisory e2e acompanhado. automatizável: sim.

## Rollback

Reverter o merge em dev; sem migração.
