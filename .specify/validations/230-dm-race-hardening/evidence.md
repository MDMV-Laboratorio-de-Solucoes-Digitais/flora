# Evidence — 230 DM race hardening (spec 212)

- Base: `github/dev@98f642b56b`; branch `feat/230-dm-race-hardening`; código testado em `e1cf2767db`; data: 2026-12-12.
- Venue: suíte front-end determinística + inspeção estrutural das janelas de interleave. Nenhuma corrida real foi reproduzida em browser (timing-dependent por natureza — prova estrutural registrada no passo 5).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: inventário + drenagem | #850 MERGED pelo SWE 20:25:02Z (229 em produção); 0 PRs abertos; sessão `rt004b` encerrada (commits em `dev`); DM-RACE-230a 128/3125 eleito (SECDEF prep 96, auditoria/tupla 72; GOV sem candidato que passe o filtro) | PASS |
| 1 | `bun run check` (apps/frontend) | svelte-check **0 erros / 0 avisos** | PASS |
| 2 | `bun run lint` | limpo após `prettier --write` no arquivo tocado (1 linha reformatada) | PASS |
| 3 | `bun run test:unit -- --run --project server` | **159 passed** (32 arquivos) — helpers de DM e demais suítes intactos | PASS |
| 4 | `bun run build` | OK (adapter-node) | PASS |
| 5 | Inspeção estrutural das 3 janelas no diff final | (a) catch-up durante load-older: guarda de entrada marca `catchUpDeferredFor` e retorna sem tocar buffers/lista; `finally` do load-older (token corrente) limpa a flag e re-dispara uma vez — exclusão mútua nos dois sentidos (load-older já era inalcançável durante `isLoadingMessages`); (b) drenagem pós-`tick()` é bloco síncrono sem awaits — handlers não intercalam entre drenar e `finally`; (c) erro: scroll capturado antes do banner e compensado pelo delta de altura após `tick()` | PASS |
| 6 | `check_gate_integrity.py` + `check_ci_path_policy.py` | oráculo PASS (**166 total**, pisos inalterados); path-policy RC=0 (diff é só frontend, nenhum espelho tocado) | PASS |
| 7 | Capturas antes/depois | **N/A justificado**: fluxo normal pixel-idêntico; a correção é de timing sob concorrência e não reproduzível de forma determinística em screenshot (precedentes 227/229) | N/A |
| 8 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidentes registrados: (a) contenção de CPU com a sessão concorrente `rt004b-flip` alongou o primeiro `cargo fmt`/commits para background (concluíram sem duplicação; nenhum resultado de rodada incompleta citado); (b) o tmpfs `/tmp` cheio do ciclo anterior estava liberado nesta sessão (2,6G livres observados na abertura) — nenhum write falhou.

## Rodada ACR 1 (PR #851) — correções antes do merge

- ACR independente (subagente em contexto limpo): **CHANGES REQUESTED** — 1 blocker determinístico (`catchUpDeferredFor` preso após troca de conversa no meio do voo: o `finally` stale pula inteiro e um load-older posterior espúrio disparava catch-up que descartava edits bufferizados) + advisories (guarda de token/seleção ausente na drenagem pós-tick; caminho de erro sem drenagem; salto cosmético pós-drenagem; deferimento consumido em re-disparo que sai cedo).
- Fixes aplicados: deferimento limpo em `didLoadMessages` (load fresco é o resync) e em `setSelectedConversation` (troca de conversa) — intencionalmente **não** no `finally` stale, que poderia apagar um deferimento feito durante um load-older mais novo; helper único `drainPendingBuffers` com guardas de token/seleção nos dois caminhos (sucesso pós-tick e erro pós-compensação) e ressync de preview centralizado.
- Advisories aceitos sem mudança: salto cosmético quando a drenagem altera a altura do conteúdo após a restauração, e deferimento consumido se o catch-up re-disparado sair cedo (lista vazia/`isLoadingMessages` — caminhos em que o load fresco já é o resync).
- Re-verificação local no head corrigido: svelte-check 0/0, lint limpo, unit server **159**, build OK.
