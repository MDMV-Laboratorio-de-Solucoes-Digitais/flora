# Evidence - 168

Ambiente: worktree `.specify/queue/worktrees/168-dm-presence-e2e`; PostgreSQL 18 descartável em `127.0.0.1:15434` (container `flora168-postgres`); portas 3000/4173 dedicadas. Nenhum banco compartilhado foi mutado (um incidente e sua reversão estão nas notas).

| Passo | Comando / ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| E1 | `bun run check` | `svelte-check found 0 errors and 0 warnings` | PASS | terminal |
| E2 | `bun run lint` | Prettier ok; ESLint exit 0 | PASS | terminal |
| E3 | `bun run test:unit -- --run --project server` | `27` arquivos / `130` testes passed | PASS | terminal |
| E4 | `bunx playwright test seed-flow.e2e.ts` (PG18 descartável, `CI=1`), 1ª tentativa | `Error: Timed out waiting 120000ms from config.webServer` (compilação inicial da API) | FAIL (ambiente) | `/tmp/opencode/e2e-168.log` |
| E5 | rebuild da API + repetição do E4 | `Timed out waiting 600s`; mint de sessão preso em `cargo-queue: lock /run/user/1000/cargo-build.lock` de outra sessão | BLOCKED (ambiente compartilhado) | `/tmp/opencode/e2e-168-r2.log` |
| E6 | 1ª versão do sinal de espera (resposta HTTP de catchup com `after=`) na CI remota | `e2e-browser` FAIL nos dois eventos: `TimeoutError: page.waitForResponse` - o catchup não dispara em carga inicial | FAIL (mudança incorreta; ACR H1) | PR #614, runs 47729518517 / 47729555497 |
| E7 | Sinal corrigido: espera pelo frame WS `DmSubscribed` (prova socket aberto + inscrição no hub), API/web/binários pré-construídos, DB descartável, `--no-deps` | `1 passed (4.8m)`; 23 auditorias WCAG 2.2 AA `sem achados`; repetido `1 passed (4.8m)` com 35 capturas em `/tmp/opencode/shots-168` | PASS (2 execuções consecutivas) | `/tmp/opencode/e2e-168-r3.log`, `/tmp/opencode/e2e-168-r4.log` |
| E8 | `e2e-browser` remoto nos dois eventos do PR final | pendente | - | - |

## Notas (2026-12-07)

- E4/E5 não chegaram a executar o teste: fila de build do cargo retida por outra sessão do notebook compartilhado. Depois disso, a verificação local de E7 usou binários já compilados (`target/debug/flora-api`, `flora-mint-session`) e servidores manuais, sem invocar cargo.
- Incidente: na primeira verificação manual, `runSql` do teste (psql sem `PGPORT`) inseriu 2 notificações no banco compartilhado `flora` de `127.0.0.1:5432`. As duas linhas foram identificadas e removidas em seguida (`DELETE 2`), restaurando o estado anterior. A partir daí `PGPORT=15434` foi exportado para o psql do teste.
- E6 é a razão pela qual a primeira versão da espera foi descartada: o evento de catchup só existe em reconexão de socket já inscrito, não em carga inicial.
- O teste usa `retries: 0` e `workers: 1`; não houve retry artificial.
