# Plan — 196 axe nas rotas de senha

## Arquivos

- `apps/frontend/tests/e2e/password-routes-a11y.e2e.ts` — NOVO: 2 casos (forçada página inteira; settings escopado à section), helpers `settleAnimations`/`auditAccessibility`/`mergeStoredAuth` espelhando o seed-flow.
- Nenhum outro arquivo de produto; nenhuma alteração em config (o `testMatch` já cobre `**/*.e2e.ts`).

## Notas de execução local

- DB descartável `flora` no PG18 local (porta via `PGPORT`), API+preview pré-subidos da worktree (o webServer do Playwright os reutiliza fora de CI), `CARGO_TARGET_DIR` compartilhado para o binário do mint no global-setup/setup.
- Se o axe encontrar violação pré-existente fora do escopo (ex.: outra seção de settings), o include da section mantém o caso focado; violação dentro do form/seção é corrigida minimamente com evidência.
