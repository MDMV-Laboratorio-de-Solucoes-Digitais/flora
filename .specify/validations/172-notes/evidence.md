# Evidence - 172

Ambiente: worktree `.specify/queue/worktrees/172-notes`; PostgreSQL 18 descartável em `127.0.0.1:15435` (container `flora172-postgres`). Nenhum banco compartilhado foi tocado.

| Passo | Comando / ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| E1 | `cargo fmt --all -- --check` | sem diff | PASS | terminal |
| E2 | `cargo clippy --workspace --all-targets -- -D warnings` | sem erros | PASS | terminal |
| E3 | `cargo test --workspace` | 185 passed / 129 ignored (13 suites) | PASS | terminal |
| E4 | `cargo test -p flora-tests 'contract::notes::db::db_' -- --ignored --test-threads=1` (PG18) | 2 passed / 0 failed | PASS | terminal |
| E5 | `python3 scripts/ci/check_gate_integrity.py` | PASS, 13 legs / 128 contratos | PASS | terminal |
| E6 | `bun run check` / `bun run lint` / `bun run test:unit -- --run --project server` | 0/0; exit 0; 29 arquivos / 134 testes | PASS | terminal |
| E7 | `e2e-browser` remoto nos dois eventos do PR | pendente | - | - |

## Notas

- Os contratos cobrem CRUD completo com validação, exclusão suave e isolamento cross-org (get/patch/delete 404, seletor de workspace estrangeiro 422).
- O teste unitário do renderer prova escape de `<script>` antes do markdown.
