# Evidence — 224 responsável no import CSV (spec 206)

- Base: `github/dev@ad3660398`; branch `feat/224-import-csv-assignee`; data: 2026-12-12.
- Venue e2e: Playwright headless contra API+preview construídos deste worktree em stack local descartável (PG18 :15433), servidores do próprio processo em portas verificadas.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: `gh pr view 833` + sondas + inspeção | #833 MERGED pelo SWE 11:06:45Z (`main=ba31c7927` — ciclo 223 em produção); 0 PRs; prod `ok=true` 7/7; tags 0; auditoria persistida pontuada 144/3125 (migração+RLS+endpoint) < CSV-picker 480/3125 | PASS |
| 1 | Leg `contract::tasks::db::db_` em PG18 fresco (target dedicado) | **14 passed / 0 failed** — fases novas verdes: form aplicado persiste `assignee_id`; form inválido ⇒ 422 sem criar; coluna explícita e inválida seguem da spec 204 | PASS |
| 2 | `cargo test --workspace` + clippy `-D warnings` + oráculo | workspace exit 0 (0 FAILED); clippy 0 erros; `all 15 db contract floors intact (162 total)` | PASS |
| 3 | `bun run check/lint/test:unit(server)/build` | svelte-check 0; lint PASS; **157 passed**; build OK | PASS |
| 4 | E2E `workspace-import-json` (3 testes) no stack local | **4 passed (1.3m)** incl. setup: CSV sem coluna + seletor ⇒ `assignee_id` = Alice no banco; banner e card conferidos na captura depois (chip Alice Admin, "via csv") | PASS |
| 5 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidentes registrados: (a) script de edição do contrato abortou na 1ª tentativa por âncora duplicada (comentário repetido em dois fns) — nenhum arquivo gravado; refeito com âncora única incluindo o contexto do `bob` e revalidado (clippy 0 + leg 14); (c) rodada remota 1 do #834: o caso CSV novo falhou no próprio prelude (`/select-org` por 429 na auto-seleção, congestionada pelos testes anteriores do arquivo) — helper `gotoTasks` com loop de reloads aplicado aos três testes do arquivo (mesmo padrão do ciclo 223), sem tocar limites; o caso JSON do 223 e o pré-existente passaram remotos. (d) rodada remota 2: pouso em /tasks ok, mas o botão Importar JSON nem renderiza — o load de permissões tomou 429 e `canWriteTasks` ficou falso sem retry na página. `gotoTasks` passa a exigir URL /tasks E botão habilitado antes de retornar (reloads entre tentativas, mesmo padrão). (b) contenção de CPU nos webServers do Playwright segue o padrão do ciclo 223 — stack pré-aquecido pelo próprio processo com portas verificadas.
