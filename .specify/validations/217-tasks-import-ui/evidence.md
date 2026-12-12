# Evidence — 217 UI de importação de tarefas em JSON (spec 199)

- Base: `github/dev@9f2b96e81`; branch `feat/217-tasks-import-ui`; data: 2026-12-11.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: `gh pr list` + `gh pr view 816` + inventário git/ledger | 0 PRs abertos; #816 MERGED pelo SWE 2026-12-11T21:57:24Z (`ef22bc399` — ciclo 216 em produção); ledger 216 `done`+escalação; INBOX Autonoma sem delta; `impl/*` + `visual/154-157` preservadas intocadas | PASS |
| 1 | `bun run check && bun run lint` | svelte-check **0 errors 0 warnings**; prettier+eslint PASS | PASS |
| 2 | `bun run test:e2e -- import-tasks-json` (stack local da worktree, PG descartável) | **2 passed** (setup + importação; 8.1s): resumo `1 tarefa(s) importada(s), 1 ignorada(s).`, erro `L2: title is required`, card criado na coluna Em andamento; screenshot `/tmp/opencode/217-shots/import-json-success.png` conferido | PASS |
| 3 | unit server + client | **153 passed** / **32 passed** | PASS |
| 4 | `bun run build` | adapter-node done | PASS |
| 5 | `check_endpoints.py` prod na abertura | `ok=true` 7/7 na 1ª sonda | PASS |
| 6 | CI remoto + ACR no PR | [NV] até o PR (job `e2e-browser` advisory executa o spec novo) | PENDING |

Incidentes registrados: (a) 1ª rodada e2e falhou no resumo — `setInputFiles` disparou antes da hidratação do `onchange` (nenhum request saiu; depuração com interceptação de rede confirmou o fluxo íntegro) → espera de `networkidle` no spec; (b) 2ª rodada: strict-mode violation — o input `type=file` também expõe role `button` com o mesmo nome acessível → `.first()` no locator do botão. 3ª rodada verde.

## Incidente pós-PR (CI advisory) → correção

- A 1ª rodada remota do `e2e-browser` no PR falhou em **arquivos seguintes**, não no nosso spec (que passou): ao auto-selecionar a org, nosso teste rotacionou o jti mintado (uso único) e deixou a sessão revogada — `password-routes-a11y` (settings) falhou por contraste sob overlay de lockSession e `workspace-export` travou no select-org.
- Correção no spec: `reseedAliceSession()` ao final do teste (mesmo padrão idempotente de `workspace-export`/`seed-flow`), restaurando a sessão smoke para os arquivos seguintes.
- Reexecução local conjunta `import-tasks-json + password-routes-a11y` (ordem alfabética real): **4 passed** (setup + import + 2 axe), 32.3s.
- Rodada remota 2 (CI, head `10512d620`): password-routes voltou a passar com o reseed, mas `seed-flow` e `workspace-export` falharam — seed-flow recebeu **429** no reload de arquivos (rate-limit por IP acumulado pela suíte inteira em ~52s) e workspace-export travou no select-org. Correção estrutural: o spec foi renomeado para `workspace-import-json.e2e.ts` (roda por último, após seed-flow/workspace-export) com reseed no **início** (padrão workspace-export); nenhum limite de gate alterado.
- Rodada remota 3 / diagnóstico local: com o import por último, a suíte local completa ainda falhou no seed-flow com **429** no reload de arquivos (limite geral 100 req/min/IP do middleware; suíte local comprime tudo em ~43s numa janela). O seed-flow **isolado** passou localmente (7.1m, 2 passed), confirmando artefato de pacing local e não regressão do ciclo — no CI, com o import por último, o segmento do seed-flow volta às condições das rodadas verdes #810/#813/#814/#816. A prova remota é o job `e2e-browser` no head corrigido.
