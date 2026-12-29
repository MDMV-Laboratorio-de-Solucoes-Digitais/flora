# Test — bug `e2e-import-json-assignee`

- **Data:** 2026-12-29
- **Worktree:** `.specify/queue/worktrees/e2e-import-json-assignee` · **Branch:** `fix/e2e-import-json-assignee` · **Base:** `origin/dev@16c4ccd90`

## Reprodução (pré-fix) `[EV]`

- CI (head `16c4ccd90`, PR #996): job `e2e-browser` 162314053605 e 162314179349 falham em `workspace-import-json.e2e.ts:127` (teste 15) com 20 passed / 1 failed. Snapshot do artefato `playwright-report` mostra `alert: Muitas tentativas. Aguarde um momento e tente novamente.`, `status: 2 tarefa(s) importada(s), 0 ignorada(s).` e quadro sem `import assignee e2e …`. Mesma falha no PR #1002 (job 162298619769).
- Arquivo isolado localmente (pré-fix, sem pressão de taxa da suíte): `4 passed` — confirma que a falha depende da janela de 60 s do limiter mono-IP compartilhada pela suíte.

## Prova pós-fix `[EV]`

- `playwright test tests/e2e/workspace-import-json.e2e.ts` (isolado): **4 passed (32,7 s)**.
- Suíte completa local (2 execuções, API real + preview + PostgreSQL 18 descartável, 21 entradas): em ambas os testes 14, 15 e 16 de `workspace-import-json.e2e.ts` **passaram sob o limiter**; na 2ª execução, `18 passed / 1 failed`, sendo a única falha `seed-flow.e2e.ts` por estourar `timeout 600 s` em host local lento (fora do escopo; o CI roda o mesmo em ~6,5 min). Na 1ª execução, falhas locais não relacionadas por backpressure do pipe de log do servidor local.
- `bun run check`: 0 erros, 1 warning pré-existente (`{@const}` em `MemberManager.svelte`); `prettier --check .` ok; `eslint tests/e2e/workspace-import-json.e2e.ts` rc 0. (`bun run lint` completo expirou localmente por contenção do host; rodado no CI.)
- Nenhum arquivo em `apps/frontend/src`, `flora-api`, `flora-core`, `flora-tests`, workflows/scripts ou dependências foi alterado; nenhum floor/gate mudou.

## Preservado

- Toast de importação (`tasks.imported` com imported/skipped), visibilidade do título no quadro e asserções SQL (`assignee_id` = Alice para item sem campo; `null` explícito preservado) continuam idênticos.
- Testes 14 (JSON simples), 16 (CSV) e os demais 18 cenários da suíte permanecem com o mesmo escopo; o helper só atua após falha de visibilidade (caminho feliz retorna na 1ª tentativa em 3 s).

## Pendente `[NV]`

- CI remoto do PR (inclui job advisory `e2e-browser` nos 21 testes) e ACR independente no head exato — observados após abrir o PR e registrados no ledger/relatório.
- Re-observação do `e2e-browser` no head atualizado de `#996` após o merge em `dev`.
