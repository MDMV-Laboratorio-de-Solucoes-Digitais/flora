# Test roadmap — 230-factory-read-permission

**Escopo:** permissão granular `factory:read` em Rust/SQL/seed/TS/UI/proxy, com backfill idempotente do builtin Admin; consumidor: operador/SWE com papel dedicado e Admin existente.

**Pré-condições:** worktree `.specify/queue/worktrees/230-factory-read-permission`, base `origin/dev@c164ec74c`, PostgreSQL 18 local com schema/seed para validar migração, Node/Bun/Rust do gate; `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1`.

| # | Ação | Esperado | Superfície |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | PASS | CLI |
| 2 | `cargo test -p flora-core models::role` | 7 passed (inclui canônico/legado/negativa org:admin) | Rust unit |
| 3 | `cargo clippy --workspace --all-targets -- -D warnings` | rc 0 | Rust lint |
| 4 | `cargo test --workspace` | 0 failed (não-DB) | Rust test |
| 5 | `psql -1 -f migration` duas vezes no DB seedado | 1ª `UPDATE 1`; 2ª `UPDATE 0`; Admin com `factory:read` | PostgreSQL 18 |
| 6 | `cargo test -p flora-tests 'contract::rbac::db::db_' -- --ignored --test-threads=1` | 7 passed (inclui wildcard 28 perms + legacy FactoryRead) | DB contract |
| 7 | Vitest server suíte completa | 39 arquivos / 203 testes PASS | Vitest server |
| 8 | `svelte-check`, prettier e eslint direcionado | 0 erros; lint rc 0 | CLI/build |
| 9 | `npm run build` | adapter-node `✔ done` | build |
| 10 | Playwright `tests/e2e/factory-read-permission.e2e.ts` (API + preview reais, fixtures no browser) | setup + 2 testes PASS; capturas 1400×900 `01-factory-read-sidebar.png` e `02-org-admin-hidden.png` | browser real |
| 11 | Scripts CI (`check_ci_path_policy`, `check_ci_canaries`, `check_gate_integrity`, `check_deploy_workflows`) + `cargo deny check bans licenses sources` | PASS | CLI |
| 12 | CI do PR no head exato + ACR independente advisory | `ci-gate`/`rust-gate` verdes; ACR sem blockers | GitHub Actions / ACR |

**Rollback:** reverter commits da branch; migration é aditiva (mantém permissão extra); papéis customizados que só tinham `org:admin` precisam de `factory:read` para manter acesso. Sem alteração de schema/RLS/dados destrutivos.
