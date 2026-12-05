# Test Roadmap - 157

| # | Ação | Esperado | Superfície | Automatizável | Captura |
|---|---|---|---|---|---|
| 1 | cargo fmt/clippy/test | verdes | Rust | sim | terminal |
| 2 | frontend check/lint/unit/build | verdes | TS | sim | terminal |
| 3 | contrato `after` existente | só segunda; 422 inválido | DB/HTTP | sim | log |
| 4 | unit WsClient catch-up | listeners no open | Vitest | sim | terminal |
| 5 | e2e existente | 4 passed | Browser | sim | logs |
| 6 | PR checks | required verdes | CI | sim | URL |

Rollback: reverter merge; sem schema/dados.