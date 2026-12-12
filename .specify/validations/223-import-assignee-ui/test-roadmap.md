# Test roadmap — 223 responsável no import pela UI (spec 205)

- Escopo/IDs: spec 205 FR-001…004 (follow-up da spec 204) + regra de screenshots dos ciclos 218/219 (par antes/depois).
- Pré-condições: worktree própria de `github/dev@e7c4d8837`; stack local descartável (PG18 `floraaudit012` :15433, API do worktree em :3000, preview em :4173) — venue headless (Playwright), sem tocar a sessão do operador.
- Superfícies: UI real (página de tarefas) + banco (assert do `assignee_id` persistido).
- Rollback: revert do merge (mudança só frontend, aditiva e atrás de seleção explícita).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Unitário do helper (projeto server) | injeta só sem a chave; preserva explícito/`null`; vazio = identidade; sem mutação | sim |
| 2 | `bun run check` + `bun run lint` + build | 0 erros; prettier/eslint PASS | sim |
| 3 | E2E `workspace-import-json` (2 testes) no stack local | seletor atribui a Alice; `null` explícito preservado (asserts no banco); resumo visível; captura depois | sim |
| 4 | Sócrates de fotos: antes (217, mesma superfície) × depois (stack real) | par versionado em `captures/`; depois inspecionado visualmente | parcial (inspeção) |
| 5 | Oráculo + checagem de escopo | 15 pisos/162 intactos; diff sem backend | sim |
| 6 | Tríade no PR: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |
