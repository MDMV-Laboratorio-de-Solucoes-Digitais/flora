# Test Roadmap - 149: Limpar rascunho ao trocar de conversa em DMs

- **Escopo**: FR-001..FR-005.
- **Pré-condições**: `bun install` em `apps/frontend`; Rust toolchain para a API do smoke; PostgreSQL 18 limpo; Chromium do Playwright instalado.
- **Portas**: em CI, API `3000` e preview `4173`. Se `4173`/`3000` estiverem ocupadas localmente, usar portas isoladas e config Playwright temporária (ignorada pelo git), mantendo o PostgreSQL em container isolado.

## Passos

| # | Ação | Esperado | Automatizável |
|---|---|---|---|
| 1 | `cd apps/frontend && bun run check` | 0 erros / 0 warnings | sim |
| 2 | `bun run lint` | Prettier + ESLint limpos | sim |
| 3 | `bun run test:unit -- --run --project server` | suíte unitária do server passa | sim |
| 4 | `bun run build` | build de produção conclui | sim |
| 5 | Smoke alvo: `CI=1 PGPORT=<porta> npx playwright test tests/e2e/seed-flow.e2e.ts` | passo `/dms` abre Bob, digita rascunho, abre Carol e verifica `textarea` vazio + botão desabilitado; repetição por clique A→B também vazia; passo 7 permanece "lista vazia" na primeira execução e em reexecuções; axe sem achados novos | sim |
| 6 | Captura `16-dms-draft-reset.png` | composer vazio após a troca de conversa | manual/script |
| 7 | Inspeção do `textarea` após clique repetido e reabertura da mesma conversa | rascunho preservado (FR-004) | manual/script |
| 8 | `python3 scripts/ci/check_gate_integrity.py` | legs/contratos intactos | sim |
| 9 | `python3 scripts/ci/check_deploy_workflows.py` | workflows de deploy válidos | sim |
| 10 | Confirmar diff: somente `dms/+page.svelte` e `seed-flow.e2e.ts` | nenhum arquivo Rust/API/migration/i18n alterado | manual |

## Captura do estado do rascunho

O e2e deve localizar o composer por `page.getByLabel(t['dms.placeholder'])`, digitar com `fill()` um valor único, trocar de conversa e afirmar `toHaveValue('')`; o botão `t['dms.send']` deve estar desabilitado enquanto o campo estiver vazio. Para a preservação, repetir o clique na conversa selecionada e confirmar o mesmo valor; na falha de envio, o alerta de erro aparece e o `textarea` mantém o texto.

## Critérios de falha

- composer com texto residual após qualquer troca → FAIL e correção antes de T004;
- rascunho apagado em clique repetido, reabertura da mesma conversa ou falha de envio → FAIL (regressão de FR-004);
- passo 7 de `/dms` quebrando por DMs residuais → FAIL de determinismo do teste;
- qualquer arquivo fora dos dois paths de implementação → escopo violado.

## Limpeza e isolamento

- O teste remove `dm_messages` e `dm_conversations` da org Acme no início, antes de qualquer `goto('/dms')`, para que a assertion de lista vazia continue válida em reexecuções.
- Nenhum dado de produção é tocado; o PostgreSQL é descartável e o seed é reaplicado pelo harness do CI.

## Rollback

Revert do merge em `dev`; a mudança é de estado local e não deixa dados, migrations ou schema.
