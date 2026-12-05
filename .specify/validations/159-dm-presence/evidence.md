# Evidence - 159: presença em DMs

Data: 2026-12-04. Alvo: worktree `159-dm-presence`, branch `feature/159-dm-presence`.

| Passo | Ação | Saída | Status |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | FMT_OK | PASS |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | CLIPPY_OK | PASS |
| 3 | `cargo test -p flora-api --lib` | 129 passed | PASS |
| 4 | frontend `eslint` | LINT_OK | PASS |
| 5 | frontend `check` | CHECK_OK | PASS |
| 6 | frontend unit | 19 passed | PASS |
| 7 | frontend build | BUILD_OK | PASS |
| 8 | E2E seed-flow | 2 passed (6.8m), presence Online/Offline | PASS |

E2E: `20-dm-presence.png`. Sem schema/dependência. Rollback: reverter merge.