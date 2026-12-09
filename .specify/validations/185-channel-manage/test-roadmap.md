# Test Roadmap — 185 channel manage

Scope: FR-001..FR-005. Surfaces: HTTP (contratos) + UI (build/unit).

## Passos

1. Gates: fmt/clippy, oracle (messaging 13, total 138), frontend check/lint/Vitest. automatizável: sim.
2. `cargo test -p flora-tests contract::messaging -- --ignored --test-threads=1` em PG18 descartável — novo contrato rename/delete + suíte completa. automatizável: sim.
3. Regressões: dms/notifications/search/websocket. automatizável: sim.
4. Remoto: 4 required SUCCESS no head + ACR independente. automatizável: sim.

## Rollback

Reverter o merge em dev; sem migração.
