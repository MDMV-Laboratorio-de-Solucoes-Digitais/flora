# Test roadmap — 205 login client suite fixes

- Escopo/IDs: `CLIENT-205a` (CORREÇÃO): projeto Vitest `client` vermelho (9/15 no `login-error.svelte.spec.ts`) desde o redesenho da página de login; nenhum CI required executa o projeto client.
- Pré-condições: worktree própria de `github/dev@2a913e525`; `bun install --frozen-lockfile`.
- Superfícies: browser real headless via Vitest (`@vitest/browser-playwright`, Chromium) — venue 1, sem janela do operador.
- Rollback: revert do merge (testes + remoção de código morto; nenhum comportamento vivo muda).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bun run test:unit -- --run --project client` (baseline em dev limpo) | RED registrado: 9 failed/15 (5 strict-mode `Entrar`, 4 firstSetup invisível) | sim |
| 2 | `bun run check` | 0 errors, 0 warnings | sim |
| 3 | `bun run lint` | exit 0 | sim |
| 4 | `bun run test:unit -- --run --project client` pós-fix | **15/15 passed** | sim |
| 5 | `bun run test:unit -- --run --project server` | 153 passed (sem regressão) | sim |
| 6 | Tríade no PR: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |

Fora de escopo: promover o projeto `client` a required no CI (decisão de governança separada — a promoção fica registrada no PR/STATE como recomendação ao SWE, não executada neste ciclo).
