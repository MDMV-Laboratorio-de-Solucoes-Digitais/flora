# Evidence - 164 WCAG e2e flake

Execução 2026-12-06 em worktree dedicada a partir de `github/dev@43c4766ba`. Superfície: UI real via Playwright (seed-flow) — sem display interativo nesta máquina; evidência é o log do runner (dispensa de screenshot registrada aqui: nenhuma ação visual nova é introduzida pela mudança, que é só código de teste).

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| S1 | `bun run check`; `bun run lint`; `bun run test:unit -- --run --project server` (apps/frontend) | svelte-check 0 errors/0 warnings; prettier+eslint exit 0; unit server 27 files/130 tests passed | PASS | terminal |
| S2 | seed-flow local (porta 3100) | `2 passed (6.0m)` — setup + smoke; 23 audits `WCAG 2.2 AA … sem achados`, incl. `/dms (conversation selected)` | PASS | log do runner |
| S3 | CI remota do PR #587 no head `de414353b` | required SUCCESS; `e2e-browser` SUCCESS nos dois eventos (push+pull_request); CLEAN — comentário no PR #587 (2026-12-06) | PASS | terminal/gh |

**Proveniência da prova local (transparência):** porta `:3000` ocupada pelo `tirateimafc` local → API na `:3100` via `FLORA_APP__PORT` + `E2E_API_ORIGIN` (o fix T002). Como o `static/config.js` comitado aponta para `:3000` (contrato local-dev; entrypoint de Docker sobrescreve), o artefato de build (`.svelte-kit/output/client/config.js`, não versionado) foi repontado para `:3100` somente para esta prova; API e preview foram os webServers do próprio Playwright (`reuseExistingServer`) com `FLORA_STORAGE__LOCAL_PATH` explícito. O build do minter contendeu com a fila `cargo-queue` (flock de máquina inteira atrás de um build longo do tirateimafc) — usado o escape documentado do wrapper (`CARGO_QUEUE_OFF=1`) só neste run. Duas tentativas anteriores falharam por infraestrutura local (timeout de carga 600s sob contenção; upload 500 por storage sem env) — registradas para honestidade, nenhuma relacionada ao produto.
