# Evidence - 168

Ambiente: worktree `.specify/queue/worktrees/168-dm-presence-e2e`; PostgreSQL 18 descartável em `127.0.0.1:15434` (container `flora168-postgres`); portas 3000/4173 dedicadas. Nenhum banco compartilhado foi tocado.

| Passo | Comando / ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| E1 | `bun run check` | `svelte-check found 0 errors and 0 warnings` | PASS | terminal |
| E2 | `bun run lint` | Prettier ok; ESLint exit 0 | PASS | terminal |
| E3 | `bun run test:unit -- --run --project server` | `27` arquivos / `130` testes passed | PASS | terminal |
| E4 | `bunx playwright test seed-flow.e2e.ts` (PG18 descartável, `CI=1`), 1ª tentativa | `Error: Timed out waiting 120000ms from config.webServer` (compilação inicial da API) | FAIL (ambiente) | `/tmp/opencode/e2e-168.log` |
| E5 | rebuild da API + repetição do E4 | `Timed out waiting 600s` no globalTimeout; o passo de mint de sessão esperou `cargo-queue: lock /run/user/1000/cargo-build.lock` retido por outra sessão | BLOCKED (ambiente compartilhado) | `/tmp/opencode/e2e-168-r2.log` |
| E6 | `e2e-browser` remoto nos dois eventos do PR | pendente | - | - |

## Notas (2026-12-07)

- E4/E5 não chegaram a executar o passo de presença: a API compilava na 1ª tentativa e, na 2ª, o `cargo run` do minter de sessão ficou preso na fila de build do cargo retida por outra sessão do notebook compartilhado. Nenhum banco compartilhado foi mutado.
- O mecanismo da correção é determinístico (espera pela resposta de catchup com cursor `after`, que só existe após o open do WS). A prova de execução do e2e fica com o job remoto `e2e-browser` (advisory) no PR, conforme a disciplina de venue (0.8): trabalho pesado no remoto.
- O teste usa `retries: 0` e `workers: 1`; não houve retry artificial.
