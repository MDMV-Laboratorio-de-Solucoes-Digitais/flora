# Evidence - 168

Ambiente: worktree `.specify/queue/worktrees/168-dm-presence-e2e`; PostgreSQL 18 descartável em `127.0.0.1:15434` (container `flora168-postgres`); portas 3000/4173 dedicadas. Nenhum banco compartilhado foi tocado.

| Passo | Comando / ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| E1 | `bun run check` | pendente | - | - |
| E2 | `bun run lint` | pendente | - | - |
| E3 | `bun run test:unit -- --run --project server` | pendente | - | - |
| E4 | `bunx playwright test seed-flow.e2e.ts` (PG18 descartável, `CI=1`) | 1ª tentativa: `Error: Timed out waiting 120000ms from config.webServer` enquanto o `cargo` compilava a API; nenhum passo de presença executou | FAIL (ambiente, não a mudança) | log `/tmp/opencode/e2e-168.log` |
| E5 | rebuild da API + repetição do E4 | pendente | - | - |
| E6 | `e2e-browser` remoto nos dois eventos do PR | pendente | - | - |

## Notas

- A 1ª tentativa não chegou a executar o teste: o limite de 120s do `webServer` expirou durante a compilação inicial da API no worktree. A API foi pré-compilada e o E4 foi repetido.
- O teste usa `retries: 0` e `workers: 1`; não houve retry artificial.
