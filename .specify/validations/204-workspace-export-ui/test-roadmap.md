# Test roadmap — 204 workspace export UI

- Escopo/IDs: `UI-204a` (IMPLEMENTAÇÃO, follow-up da spec 190): botão "Exportar workspace" na página de tarefas, espelhando `exportTasks()`; backend já entregue no ciclo 203 (#781).
- Pré-condições: worktree própria de `github/dev@c5d2000dd`; backend do export no ar para o e2e.
- Superfícies: UI real (Chromium headless, venue 1 — Desktop Chrome do config, sem janela do operador).
- Rollback: revert do merge (frontend-only; endpoint já existe independente desta UI).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bun run check && bun run lint` | 0 erros; lint limpo | sim |
| 2 | `bun run test:unit -- --run --project server` | suíte verde (sem regressão das 153 anteriores) | sim |
| 3 | `bun run build` | build ok | sim |
| 4 | Playwright headless `workspace-export.e2e.ts` (servidores locais reusados, PG18 descartável): botão visível/habilitado → download real → JSON parseado com workspace/org corretos + mensagem de sucesso; captura `workspace-export-tasks.png` | PASS + captura | sim |
| 5 | CI remoto no PR (frontend-build required; e2e-browser advisory roda a suíte) | required SUCCESS no head exato | sim |
| 6 | ACR independente | sem blocker determinístico | parcial (agente revisor) |
