# Evidence — 229-factory-jobs-screen

**Data:** 2026-12-28 · **Worktree:** `.specify/queue/worktrees/229-factory-jobs-screen` ·
**Branch:** `feature/229-factory-jobs-screen` · **Base:** `github/dev@9c4e0c32b`
(PRs #992 deps e #993 docs já mergeados em `dev`).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `bun install --frozen-lockfile` | 264 pacotes instalados; lock em sincronia | PASS |
| 2 | `bun run test:unit -- --run --project server tests/unit/factory-jobs-types.test.ts tests/unit/factory-jobs-utilities.test.ts tests/unit/factory-jobs-server.test.ts tests/unit/factory-jobs-table.svelte.spec.ts` | 4 arquivos / 23 testes PASS | PASS |
| 3 | `bun run test:unit -- --run --project server` | 38 arquivos / 199 testes PASS | PASS |
| 4 | `bun run test:unit -- --run --project client src/lib/components/factory/MediaPreview.svelte.spec.ts` | 1 arquivo / 1 teste PASS (abre, alt/legenda, Escape) | PASS |
| 5 | `bun run check` | `svelte-check found 0 errors and 1 warning` (warning legado `{@const}`) | PASS |
| 6 | `bun run lint` | prettier OK; eslint exit 0 | PASS |
| 7 | `bun run build` | adapter-node `✔ done` | PASS |
| 8 | Playwright/axe `tests/e2e/factory-jobs-a11y.e2e.ts` com API real `:3000`, web real `:4173`, DB seeded e storageState mintado; requisições do browser para `/api/factory-jobs` interceptadas com fixture `ok.json` | 1 passed; axe sem achados em tabela, quadro, diálogo de mídia e dark mode | PASS |
| 9 | Capturas reais headless 1400×900 | `00-antes-sidebar.png` (build dev/PR #992 sem a feature), `01-factory-table.png`, `02-factory-board.png`, `03-factory-media-dialog.png` | PASS |
| 10 | scripts CI | `check_ci_path_policy.py`, `check_ci_canaries.py`, `check_gate_integrity.py`, `check_deploy_workflows.py` PASS | PASS |
| 11 | CI remoto no head do PR | `[NV]` na escrita; recheck ao vivo `ci-gate`/`rust-gate` verdes no head exato antes do merge | NV |

**Lacunas registradas:** o E2E de UI intercepta `/api/factory-jobs` no browser com fixture do
contrato; o proxy real `+server.ts` (authz `/api/v1/roles/me`, chamada ao hub, timeout, erros)
é coberto pelos testes unitários `factory-jobs-server.test.ts` (inclui corpo lento/timeout).
A integração com o hub real `factory-jobs/1` permanece `[NV]`. O `bun run test:e2e` padrão usa
`globalSetup` de mint (`cargo build`) que ficou bloqueado no host por lock cargo de outro
projeto; o mesmo spec foi executado com API/web reais já iniciados e storageState equivalente.
Sem PII/segredo nos artefatos; fixtures só usam URLs de exemplo/PR e mídia data URI.
