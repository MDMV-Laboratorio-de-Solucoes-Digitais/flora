# Evidence — 229-factory-jobs-screen

**Data:** 2026-12-28 · **Worktree:** `.specify/queue/worktrees/229-factory-jobs-screen` ·
**Branch:** `feature/229-factory-jobs-screen` · **Base:** `origin/dev@71604332d` +
merge deps `chore/deps-latest-stable` (PR #992, `e2b805ca1`).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `bun install --frozen-lockfile` | 264 pacotes instalados; lock em sincronia | PASS |
| 2 | `bun run test:unit -- --run --project server tests/unit/factory-jobs-{types,utilities,server,table.svelte.spec}.test.ts` | 4 arquivos / 22 testes PASS | PASS |
| 3 | `bun run test:unit -- --run --project server` | 38 arquivos / 198 testes PASS | PASS |
| 4 | `bun run test:unit -- --run --project client src/lib/components/factory/MediaPreview.svelte.spec.ts` | 1 arquivo / 1 teste PASS (abre, alt/legenda, Escape) | PASS |
| 5 | `bun run check` | `svelte-check found 0 errors and 1 warning` (warning legado `{@const}`) | PASS |
| 6 | `bun run lint` | prettier OK; eslint exit 0 | PASS |
| 7 | `bun run build` | adapter-node `✔ done` | PASS |
| 8 | Playwright/axe `tests/e2e/factory-jobs-a11y.e2e.ts` com API+web reais (`127.0.0.1:3000/4173`), DB seeded e storageState mintado; `/api/factory-jobs` e `/api/v1/roles/me` interceptados com fixture `ok.json` | 1 passed; `WCAG 2.2 AA em /factory (tabela): sem achados`; `(quadro): sem achados`; `(dark mode): sem achados` | PASS |
| 9 | Capturas reais headless 1400×900 | `00-antes-sidebar.png`, `01-factory-table.png`, `02-factory-board.png`, `03-factory-media-dialog.png` | PASS |
| 10 | scripts CI | `check_ci_path_policy.py`, `check_ci_canaries.py`, `check_gate_integrity.py`, `check_deploy_workflows.py` PASS | PASS |
| 11 | CI remoto no head do PR | `[NV]` até abrir o PR; observar `ci-gate`/`rust-gate` verdes no head final | NV |

**Notas:** a integração com o hub real `factory-jobs/1` permanece `[NV]` (PR do hub não
implantado no ambiente local; fixtures determinísticos do contrato). O `bun run test:e2e`
padrão depende do `globalSetup` (`cargo build` do mint) que ficou bloqueado por lock global de
outro projeto no host; o mesmo spec Playwright foi executado com servidores reais já iniciados
e storageState equivalente (JWT HS256 com claims do mint), resultando em PASS. O job
`e2e-browser` do CI é advisory e roda o setup padrão.

Sem PII/segredo nos artefatos; fixtures só usam URLs de exemplo/PR e mídia data URI.
