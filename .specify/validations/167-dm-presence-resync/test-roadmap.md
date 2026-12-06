# Test roadmap - 167 dm presence resync

Superfície: frontend (UI real de DM). Capturas: sem display interativo nesta máquina; evidência = log do runner e do Playwright (justificativa registrada) + gates CLI.
Pré-condições: PG host `127.0.0.1:5432/flora`, browsers instalados, porta API 3100 livre. Rollback: reverter merge.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | `bun run check && bun run lint && bun run test:unit -- --run --project server` | exit 0 | sim |
| S2 | seed-flow local (porta 3100, como no ciclo 164): passo de presença pós-reload (`/dms`, Online→Offline) | teste PASS, 23 audits sem achados | sim |
| S3 | CI remota do PR: `e2e-browser` nos eventos push e pull_request | SUCCESS nos dois | sim |

Evidência por passo em `evidence.md`.
