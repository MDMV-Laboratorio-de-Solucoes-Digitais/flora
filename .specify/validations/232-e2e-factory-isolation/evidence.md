# Evidence — 232-e2e-factory-isolation

**Data:** 2026-12-28 · **Worktree:** `.specify/queue/worktrees/232-e2e-factory-isolation` · **Branch:** `fix/e2e-factory-isolation` · **Base:** `github/dev@62775caa3`.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `prettier --write` + `eslint` em `tests/e2e/factory-read-permission.e2e.ts` | rc 0 | PASS |
| 2 | `npx playwright test tests/e2e/factory-read-permission.e2e.ts` (API real :3000 + preview :4173; todas as chamadas `/api/**` interceptadas no browser + WebSocket stub) | `3 passed` (setup + 2 cenários, 10.0s); API log sem requests do spec além dos 2 checks do setup | PASS |
| 3 | Suíte E2E completa local com API recém-reiniciada | `seed-flow.e2e.ts` passa do ponto do 429 (14s) e percorre auditorias WCAG; execução local atingiu timeout de 360s por duração/lentidão da máquina | PASS parcial |
| 4 | `e2e-browser` no CI do PR | `[NV]` até observação no head | NV |

**Limites:** o proxy real e o 403 continuam cobertos em `factory-jobs-server.test.ts`; este PR só altera o teste E2E. Sem mudança de produto/UI.
