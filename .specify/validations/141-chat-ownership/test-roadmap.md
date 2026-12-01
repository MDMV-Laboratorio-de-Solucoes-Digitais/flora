# Test Roadmap — 141: Gestão de mensagens do próprio autor e autoria escopada à organização

- **Slug**: `141-chat-ownership` · **Data**: 2026-12-01
- **Escopo**: FR-001..FR-006 (`T001`–`T003`).
- **Pré-condições**: Postgres 18 descartável em `127.0.0.1:15441`, `FLORA_DATABASE__POSTGRES_URL`/`DATABASE_URL` iguais, seed local (`dev-seed.sql` + `scripts/dev-smoke-session.sql`) para o E2E, `bun install` em `apps/frontend`.
- **Superfícies**: HTTP (contratos Rust) e UI (`/channels` no navegador headless do Playwright).
- **Rollback**: reverter o merge do PR; nenhuma migration ou dado é alterado.

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | exit 0 | sim |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 | sim |
| 3 | `cargo deny check bans licenses sources` | exit 0 | sim |
| 4 | `cargo test --workspace` | todos verdes | sim |
| 5 | `cargo test -p flora-tests 'contract::messaging::db_' -- --ignored --test-threads=1` | `6 passed; 0 failed` | sim |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | PASS, 11 legs / 96 | sim |
| 7 | `python3 scripts/ci/check_deploy_workflows.py --self-test` | PASS | sim |
| 8 | `bun run check` / `lint` / `test:unit -- --run --project server` / `build` | exit 0 | sim |
| 9 | `bun run test:e2e` | `4+ passed`, WCAG 2.2 AA sem achados | sim |
| 10 | UI `/channels`: postar mensagem, Editar, alterar texto, Salvar | texto atualizado e selo "editada" visível | sim (E2E) |
| 11 | UI `/channels`: Excluir → Confirmar | mensagem removida da lista | sim (E2E) |
| 12 | UI `/channels`: mensagem de outro autor | sem botões Editar/Excluir | sim (E2E) |

- **Capturas**: passos 9–12 capturam PNG (dir `E2E_SCREENSHOT_DIR`) e são publicados; saídas de terminal dos passos 1–8 vão em `evidence.md`.
