# Test Roadmap — 139: Quadro colaborativo de tarefas por workspace

Escopo: `T001` (`#480`), `T002` (`#481`), `T003` (`#482`). Superfícies: CLI, HTTP e UI real (Playwright Chromium). Rollback: `git revert` do PR em `dev`.

| # | Ação | Resultado esperado | Automatizável? |
|---|------|--------------------|----------------|
| 1 | `cargo fmt --all -- --check` | exit 0 | sim |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 | sim |
| 3 | `cargo deny check bans licenses sources` | exit 0 | sim |
| 4 | `cargo test --workspace` | exit 0 | sim |
| 5 | `cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1` (PG18) | `8 passed` | sim |
| 6 | `cargo test -p flora-tests 'contract::notifications::db_' -- --ignored --test-threads=1` | `6 passed` | sim |
| 7 | `python3 scripts/ci/check_gate_integrity.py` | PASS, `11 legs / 94 total` | sim |
| 8 | `bun run check`, `bun run lint` | 0 erros | sim |
| 9 | `bun run test:unit -- --run --project server` | todos passam | sim |
| 10 | `bun run build` | exit 0 | sim |
| 11 | Playwright Chromium (`seed-flow.e2e.ts`) em API/preview isolados + PG18 descartável | `4 passed`, 0 achados WCAG 2.2 AA | sim |

Capturas: `02-tasks-board.png`, `02b-tasks-collaborative-light.png`, `17-tasks-dark-mode.png` (Gist público, nenhum PNG no git).
