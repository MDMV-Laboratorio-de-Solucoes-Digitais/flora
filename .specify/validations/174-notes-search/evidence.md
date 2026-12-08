# Evidence - 174

Ambiente: worktree `.specify/queue/worktrees/174-notes-search`; PostgreSQL 18 descartável em `127.0.0.1:15435`. Nenhum banco compartilhado foi tocado.

| Passo | Comando / ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| E1 | `cargo fmt --all -- --check` | sem diff | PASS | terminal |
| E2 | `cargo clippy --workspace --all-targets -- -D warnings` | sem erros | PASS | terminal |
| E3 | `cargo test --workspace` | 187 passed / 0 failed | PASS | terminal |
| E4 | `cargo test -p flora-tests 'contract::search::db_' -- --ignored --test-threads=1` (PG18) | 9 passed / 0 failed (contrato novo incluso) | PASS | terminal |
| E5 | `python3 scripts/ci/check_gate_integrity.py` | PASS, 13 legs / 129 contratos | PASS | terminal |
| E6 | `bun run check` / `bun run lint` / `bun run test:unit -- --run --project server` | 0/0; exit 0; 29 arquivos / 134 testes | PASS | terminal |
| E7 | `e2e-browser` remoto nos dois eventos do PR | pendente | - | - |

## Notas

- O contrato novo prova nota encontrada por termo do título, tipo `note`, exclusão de nota apagada e isolamento por org.
- O label `note` foi adicionado ao mapa de tipos da UI.
