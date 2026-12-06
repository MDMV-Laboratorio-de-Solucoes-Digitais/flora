# Test roadmap - 164 WCAG e2e flake

Superfície: UI real via Playwright (seed-flow) — capturas só se `E2E_SCREENSHOT_DIR` setado (padrão do harness: sem display interativo aqui; evidência é o relatório do Playwright + log do runner, com justificativa de dispensa de screenshot nesta linha).
Pré-condições: PG18 em `127.0.0.1:5432` db `flora` (host, já disponível), browsers Playwright instalados, porta API alternativa 3100 livre. Rollback: reverter merge (só teste).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | `bun run check` + `bun run lint` + `bun run test:unit -- --run --project server` (apps/frontend) | exit 0 | sim |
| S2 | seed-flow local porta 3100: `bunx playwright test tests/e2e/seed-flow.e2e.ts -g 'smoke: select-org'` com envs do job CI (PORT 3100) | teste único PASS incl. audit `/dms (conversation selected)` e os demais 22 audits | sim |
| S3 | CI remota do PR: required checks + `e2e-browser` (advisory) nos eventos push/pull_request | required SUCCESS; e2e SUCCESS nos dois eventos | sim |

Evidência por passo em `evidence.md` (comando → saída → PASS/FAIL).
