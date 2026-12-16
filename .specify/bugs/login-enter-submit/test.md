# Testes — Enter no login (2026-12-16)

## Roteiro executado (local, worktree `login-enter`, apps/frontend)

| Passo | Comando | Resultado `[EV]` |
|---|---|---|
| Install | `bun install --frozen-lockfile` | 270 packages, lockfiles intactos |
| Svelte/TS | `bun run check` | 0 errors, 0 warnings |
| Lint/format | `bun run lint` | prettier OK + eslint OK |
| Spec de componente (browser headless) | `bun run test:unit -- --run --project client "src/routes/(auth)/login-error.svelte.spec.ts"` | 17 passed (inclui o novo Enter→submit; Playwright headless shell instalado no ambiente por `bunx playwright install chromium --only-shell`) |
| Suíte required (server) | `bun run test:unit -- --run --project server` | 34 files, 176 passed |

## Evidência de comportamento (por que não há screenshot)

A mudança é de interação, não visual: o par antes/depois de tela seria
idêntico (o form tem `display: contents`). A prova determinística é o
teste de browser acima, que executa o componente real em Chromium
headless e verifica o efeito observável (token de sessão setado após
Enter). Modo declarado: headless, viewport default do provider, comando
citado na tabela.

## Prova viva pós-merge (operacional)

1. Merge em `dev` → deploy staging do web.
2. Em https://flora-staging-web.mdmv.qzz.io/login: clicar no campo de
   senha e apertar Enter → formulário envia.

## Rollback

Reverter os 2 arquivos volta ao comportamento atual (Enter inerte).
