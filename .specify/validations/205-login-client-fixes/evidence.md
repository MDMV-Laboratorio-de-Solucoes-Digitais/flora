# Evidence — 205 login client suite fixes

- Base: `github/dev@2a913e525`; branch `fix/205-login-client-tests`; data: 2026-12-11.
- Venue: Chromium headless via Vitest browser mode (projeto `client`).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `bun run test:unit -- --run --project client` (checkout compartilhado, pré-fix) | **9 failed / 6 passed (15)** em `login-error.svelte.spec.ts`: 5× strict-mode (`'Entrar'` casa também `'Entrar com SSO'`), 3× timeout esperando botão firstSetup, 1× elemento não encontrado | RED (baseline) |
| 2 | `bun run check` | `svelte-check found 0 errors and 0 warnings` | PASS |
| 3 | `bun run lint` | `All matched files use Prettier code style!` exit 0 | PASS |
| 4 | `bun run test:unit -- --run --project client` pós-fix | **15 passed (15)**, 2 arquivos | PASS |
| 5 | `bun run test:unit -- --run --project server` | 153 passed (31 arquivos) | PASS |
| 6 | CI remoto + ACR no PR | [NV] até o PR; merge só com tríade | PENDING |

Diagnóstico: o redesenho da página passou a renderizar o formulário de setup direto quando `canBootstrap` (instalação vazia) e manteve o botão "Fazer primeira configuração" num ramo `{:else}` com guarda `{#if canBootstrap}` — inalcançável por construção; em 409 o handler volta `canBootstrap=false` (formulário de login). Correções: testes ao fluxo entregue (setup direto, `exact: true` no submit, ausência do formulário via placeholder) e remoção do bloco morto + chaves i18n órfãs (`auth.login.newInstall`, `auth.login.firstSetup`).
