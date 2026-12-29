# Assessment — bug `e2e-import-json-assignee`

- **Data:** 2026-12-29
- **Origem:** advisory `e2e-browser` vermelho no head `16c4ccd90` (PR #996 `dev → main`) e no head `c9da8c940` (PR #1002), sempre no mesmo teste: `tests/e2e/workspace-import-json.e2e.ts:127` — “importa JSON atribuindo o responsável selecionado aos itens sem assignee_id”.
- **Tipo:** `CORREÇÃO` (teste e2e determinístico sob o limiter mono-IP da suíte; nenhum path de UI/API é alterado).
- **Consumidor nomeado:** job advisory `e2e-browser` (21 testes) e a promoção `dev → main` (#996), cujo sinal de CI fica vermelho apesar de `ci-gate`/`rust-gate` verdes.

## Evidência `[EV]`

- Job 162314053605 (run 52468416336, head `16c4ccd90`): `1 failed / 20 passed (8.2m)`; teste 15 `workspace-import-json.e2e.ts:127` falha em `expect(page.getByText(assignedTitle)).toBeVisible()` com `Timeout: 5000ms` / `element(s) not found`. https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/52468416336/job/162314053605
- Job 162314179349 (run 52468423430, mesmo head): falha idêntica. https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/52468423430/job/162314179349
- Job 162298619769 (run 52463713819, PR #1002 head `c9da8c940`): falha idêntica. https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/52463713819/job/162298619769
- Artefato `playwright-report` (id 18124100085) do run 52468416336 — snapshot da página no momento da falha:
  - `alert: Muitas tentativas. Aguarde um momento e tente novamente.` (429 do limiter geral mono-IP da suíte, 100 req/60 s);
  - `status: 2 tarefa(s) importada(s), 0 ignorada(s).` (import JSON já concluiu no servidor);
  - quadro (`Quadro do workspace`) com apenas as tarefas antigas (`import json e2e …` e `Write API documentation`), sem os dois títulos recém-importados.
- O teste 16 (CSV) seguinte passou em **46.2 s** — o helper `gotoTasks` do próprio arquivo faz reload/espera até a janela de 60 s reabrir; o mesmo não existe após o import.
- Rodando o arquivo isolado localmente (`workspace-import-json.e2e.ts`), os 4 testes passam (sem a pressão de taxa da suíte completa) — confirma que a falha depende da janela de rate limit compartilhada pela suíte.

## Comportamento atual

Depois do import bem-sucedido, `importTasksJson`/`importTasks` (`apps/frontend/src/routes/(app)/tasks/+page.svelte`) atualizam `successMessage` e aguardam `loadTasks()`. Se o `GET /api/v1/tasks` desse refresh cai no 429 do limiter geral, o `catch` exibe `error.rateLimited` e o quadro permanece com a lista anterior; o toast de sucesso continua visível. O teste espera o título novo por apenas 5 s e falha.

## Comportamento esperado

Sob 429 transitório no refresh pós-import, o teste deve aguardar/recarregar a lista (como `gotoTasks` já fazia para o auto-select de org) até o quadro renderizar a tarefa importada, preservando todas as asserções de sucesso e de banco (assignee selecionado aplicado, `null` explícito preservado).

## Comportamento preservado

- Nenhuma mudança em API, backend, schema, permissões, UI ou lógica `withImportAssignee`; nenhuma asserção removida ou afrouxada (toast de importação, visibilidade do título, SQL de `assignee_id` e `<null>`).
- O limiter (`rate_limit.rs`) e a política de 100 req/60 s permanecem intactos; o comportamento de exibir `Muitas tentativas` quando o refresh é limitado permanece como está.
- Testes 14 (JSON simples), 16 (CSV) e demais 20 cenários da suíte continuam iguais em escopo.

## Causa raiz

Acúmulo de requisições da suíte e2e (18 testes antes do teste 15, incluindo `seed-flow` de 6.5 min) compartilhando a mesma chave `general:127.0.0.1` do limiter em processo. O import em si conclui (`imported: 2`) e o toast aparece; o `loadTasks()` imediato recebe 429 e a lista não é atualizada; o teste só dá 5 s para o título aparecer. É um defeito de robustez do teste ao 429 transitório já conhecido no arquivo (comentário do `gotoTasks` sobre “o limiter geral mono-IP da suíte”), não um defeito funcional do import.

## Fora de escopo

Reduzir/aumentar o limiter, mudar backend/import, adicionar retry automático de 60 s na UI, alterar o helper `gotoTasks`, tocar em `build-and-push` (webhook Coolify, Tier 4/SE).
