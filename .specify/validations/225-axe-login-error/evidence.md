# Evidence — 225 axe nas variantes ?error= do login (spec 207, GOV)

- Base: `github/dev@3609a901a`; branch `feat/225-axe-login-error`; data: 2026-12-12.
- Venue: Playwright headless contra API+preview construídos deste worktree em stack local descartável (PG18 `floraaudit012` :15433); servidores do próprio processo em portas verificadas; nenhum browser foreground tocado.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: inventário + `gh pr view 836` + sondas | #836 MERGED pelo SWE 2026-12-12T12:46:11Z (`main=13d9a8d4c3` — ciclo 224 em produção); 0 PRs; prod `ok=true` 7/7; tags 0; preservadas intocadas | PASS |
| 1 | `bun run check` + `bun run lint` (após prettier --write) | svelte-check 0 erros; lint PASS ("All matched files use Prettier code style!") | PASS |
| 2 | E2E `workspace-password-routes-a11y` no stack local | **5 passed (27.5s)** incl. setup: login público, **`/login?error=session_expired` e `/login?error=sso_failed` com "sem achados"**, troca forçada light+dark, settings light+dark | PASS |
| 3 | `python3 scripts/ci/check_gate_integrity.py` | `ok all 15 db contract floors intact (162 total)` | PASS |
| 4 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidentes registrados: (a) o wrapper local `~/.local/bin/cargo` (fila global `flock` de builds) travou o `cargo run` do mint do setup por >900s — com outra sessão na fila; o binário direto do target dedicado rodou instantâneo, e a rodada verde final usou o escape documentado `CARGO_QUEUE_OFF=1` só para o processo local (nenhum limite de produto/gate alterado); (b) o daemon do shell foi reiniciado no meio de uma rodada intermediária (servidores próprios permaneceram no ar e foram encerrados por PID/porta ao fim). Screenshots: N/A — mudança só de teste, sem superfície de produto (precedente specs 196/202).
