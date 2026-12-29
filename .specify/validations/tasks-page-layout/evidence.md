# Evidence — tasks-page-layout

**Data:** 2026-12-28 · **Worktree:** `.specify/queue/worktrees/tasks-layout` · **Branch:** `fix/tasks-page-layout` · **Base:** `origin/dev@adadb4b16` · **Commit de código/captura depois:** `b3d82254f`.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `npx playwright test tests/e2e/tasks-layout.e2e.ts` no build `adadb4b16` (pré-fix), API real `:3000` (sessão/setup), preview real `:4173`, `/api/**` mockado no browser (fixtures) + `StubWebSocket` | setup passou; cenário falhou em `boardScrollWidth <= boardClientWidth + 1`: `boardClientWidth=506`, limite `<= 507`, recebido `boardScrollWidth=1008`; captura `01-tasks-antes.png` (1400×900) | RED reproduzido `[EV]` |
| 2 | após os fixes, rebuild + `npx playwright test tests/e2e/tasks-layout.e2e.ts` | `2 passed` (setup + cenário); 3 colunas dentro do `#task-board` (largura ≥240), `boardScrollWidth <= boardClientWidth + 1` em 1400×900 e 1280×800, painel de criação acima do quadro, sem overflow do documento em 1400×900, 1280×800, 1024×768 e 900×700; scroll interno do quadro (`boardScrollWidth > boardClientWidth`) em 1024×768 e 900×700; captura `02-tasks-depois.png` (1400×900) | PASS `[EV]` |
| 3 | axe WCAG 2.2 AA na página `/tasks` com o layout novo | `WCAG 2.2 AA em /tasks (layout): sem achados` | PASS `[EV]` |
| 4 | `prettier --write` + `eslint` nos 3 arquivos alterados | rc 0 (após corrigir nomes/parâmetro do teste) | PASS `[EV]` |
| 5 | `svelte-kit sync && svelte-check --tsconfig ./tsconfig.json` | `svelte-check found 0 errors and 1 warning in 1 file` (warning legado `{@const}` em `MemberManager.svelte`) | PASS `[EV]` |
| 6 | `npm run build` | `✔ done` (adapter-node) | PASS `[EV]` |
| 7 | `bun run test:unit -- --run --project server` | 39 arquivos / 203 testes PASS | PASS `[EV]` |
| 8 | `cargo test`/gates Rust | não aplicável: diff somente frontend/teste/docs; `rust-build` do CI revalida workspace sem mudança | N/A |
| 9 | CI remoto no head exato + ACR independente | `[NV]` na escrita; babysitter registra checks e ACR antes do merge | NV |

**Mídia:** capturas reais em `.specify/validations/tasks-page-layout/screenshots/` — `01-tasks-antes.png` (base `adadb4b16`) e `02-tasks-depois.png` (commit `b3d82254f`), ambas 1400×900, app em preview real com fixtures sintéticas de 3 tarefas (uma por coluna), sem PII/segredo.

**Limites:** o teste E2E mocka `/api/**` no browser (fixtures sintéticas) para determinismo e isolamento do rate limit; a API real participa apenas do setup de sessão; os contratos reais de API/DB não foram alterados. A suíte E2E completa e o job `e2e-browser` no CI são a prova final de regressão (seed-flow, export/import). Safari/iOS não executado (`[NV]`).
