# Test Roadmap — 140: Endurecimento do quadro de tarefas

- **Slug**: `140-task-board-hardening` · **Data**: 2026-12-01
- **Escopo**: FR-001..FR-007 (`T001`–`T003`).
- **Pré-condições**: Postgres 18 descartável em `127.0.0.1:15441` (`docker run postgres:18-alpine`), `FLORA_DATABASE__POSTGRES_URL` e `DATABASE_URL` iguais, seed local (`dev-seed.sql` + `scripts/dev-smoke-session.sql`) para o E2E, `bun install` em `apps/frontend`.
- **Superfícies**: HTTP (`curl`/contratos Rust) e UI (`/tasks` no navegador headless do Playwright).
- **Rollback**: reverter o merge do PR; nenhuma migration ou dado é alterado.

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | exit 0 | sim |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 | sim |
| 3 | `cargo deny check bans licenses sources` | exit 0 | sim |
| 4 | `cargo test --workspace` | todos verdes | sim |
| 5 | `cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1` | `9 passed; 0 failed` | sim |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | PASS, 11 legs / 95 | sim |
| 7 | `python3 scripts/ci/check_deploy_workflows.py --self-test` | PASS | sim |
| 8 | `bun run check` / `bun run lint` / `bun run test:unit -- --run --project server` / `bun run build` | exit 0 | sim |
| 9 | `bun run test:e2e` | `4+ passed`, `WCAG 2.2 AA` sem achados | sim |
| 10 | Navegador em `/tasks` com `PATCH` interceptado para 500 | `<select>` volta ao valor persistido; banner de erro com `role="alert"` | manual (capacidade: rota interceptada) |
| 11 | Navegador: excluir → cancelar | foco retorna ao botão "Excluir" do cartão | manual (foco só visível na sessão) |

- **Capturas**: passos 9–11 registram PNG em `.specify/validations/140-task-board-hardening/captures/` e são publicados em Gist (linkar no PR). Passos 1–8 têm saída de terminal colada em `evidence.md`.
