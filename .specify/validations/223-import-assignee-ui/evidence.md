# Evidence — 223 responsável no import pela UI (spec 205)

- Base: `github/dev@e7c4d8837`; branch `feat/223-import-assignee-ui`; data: 2026-12-12.
- Venue: Playwright headless (Desktop Chrome) contra API+preview construídos deste worktree em stack local descartável (PG18 `floraaudit012` :15433); nenhum browser foreground tocado.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: inventário + `gh pr view 830` + `check_endpoints.py` | 0 PRs p/ `dev`; #830 MERGED pelo SWE 05:37:28Z (`main=eaa36bd10`, ciclo 222 em produção); prod `ok=true` 7/7 pós-deploy; delta INBOX já dispositionado; export CSV já emite `assignee_id` [EV lido] — candidato de paridade de export morto na inspeção | PASS |
| 1 | `bun run check` + `bun run lint` | svelte-check 0 erros; prettier+eslint PASS (após `--write` no spec e2e) | PASS |
| 2 | `bun run test:unit -- --project server` | **157 passed** (153 + 4 novos do helper `withImportAssignee`) | PASS |
| 3 | E2E `workspace-import-json` no stack local (2 testes) | **3 passed (3.2m)** incl. setup: seletor atribui Alice ao item sem campo e preserva o `null` explícito — asserts no banco (`assignee_id` = Alice / IS NULL) + resumo visível | PASS |
| 4 | Capturas antes/depois | depois: seletor "Responsável no import" = Alice Admin no cabeçalho, banner "2 tarefa(s) importada(s)", card com chip Alice Admin e o de `null` como "Sem responsável" (inspecionada); antes: superfície do ciclo 217 (mesmo cabeçalho sem o seletor) | PASS |
| 5 | Build + oráculo | `bun run build` OK; oráculo PASS — 15 pisos/162 intactos (diff sem backend) | PASS |
| 6 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidentes registrados: (a) contenção de CPU no lançamento paralelo dos webServers do Playwright (`npm run build` 55s isolado) estourou o readiness de 120s numa rodada e o `globalTimeout` de 900s em outra → stack pré-aquecido pelo próprio processo (API+preview do worktree, portas verificadas) e reuso local do config; captura continua do build fresco deste branch; (f) rodada remota 1 do #831: `e2e-browser` FAILURE deterministica 2x no spec do ciclo 221 (`workspace-revoked-notice` parado em `/select-org` — auto-selecao sob limiter mono-IP/jti rotado, perturbada pelo caso novo do import-json; o teste novo passou remoto em 898ms) -> prelude do spec-alvo endurecido (reseed da sessao smoke + revisita cruzando a janela, padroes do import-json/221), sem tocar limites; reverificacao remota no head novo. (g) rodada remota 2: mesma falha apos reseed+revisita unica — `error-context.md` do artifact mostra "Muitas tentativas" (429 no GET /organizations) nas duas montagens: a revisita unica caiu na mesma janela de 60s e a pagina nao retenta o load apos 429. Correcao final: loop de reloads com expect curto ate pousar em /tasks (remonta e re-dispara a auto-selecao a cada tentativa), teto dentro do timeout do teste. (b) `pkill -f` casou com a própria linha de comando (SIGTERM 143) ao derrubar o stack — encerramento refeito por porta/PID.
