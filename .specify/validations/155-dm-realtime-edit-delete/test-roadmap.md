# Test Roadmap - 155

## Escopo
FR-001..FR-006, T001..T007. Superfícies: Rust hub/WS/REST, UI `/dms`, WebSocket update/delete.

## Pré-condições
- PostgreSQL 18, seed Alice/Bob, worktree 155, node_modules compartilhado.

## Roteiro
| # | Ação | Esperado | Superfície | Automatizável | Captura |
|---|---|---|---|---|---|
| 1 | `cargo fmt --check` | exit 0 | Rust | sim | terminal |
| 2 | `cargo clippy --workspace --all-targets -D warnings` | exit 0 | Rust | sim | terminal |
| 3 | `cargo test -p flora-api --lib` | round-trips passam | Rust | sim | terminal |
| 4 | `bun run check` | 0/0 | TS/Svelte | sim | terminal |
| 5 | ESLint | limpo | TS/Svelte | sim | terminal |
| 6 | `bun run test:unit --run --project server` | update/delete dispatch passam | Vitest | sim | terminal |
| 7 | `bun run build` | ok | SvelteKit | sim | terminal |
| 8 | E2E 7c-2 | Bob edita; Alice vê badge; Bob exclui; Alice vê vazio | Browser | sim | `20-dm-realtime-edit-delete.png` |
| 9 | E2E axe | sem achados | Browser | sim | log |
| 10 | PR checks | required verdes | CI | sim | URL |

## Rollback
Reverter merge; sem schema/dados; clientes antigos ignoram eventos.