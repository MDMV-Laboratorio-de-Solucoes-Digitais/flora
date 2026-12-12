# Test roadmap — 224 responsável no import CSV (spec 206)

- Escopo/IDs: spec 206 FR-001…004 (assimetria JSON×CSV da spec 205) + regra de screenshots 218/219.
- Pré-condições: worktree própria de `github/dev@ad3660398`; PG18 descartável p/ contratos; stack local p/ e2e (headless).
- Superfícies: HTTP multipart (contrato) + UI real (upload CSV com seletor) + banco (asserts de `assignee_id`).
- Rollback: revert do merge (campo opcional aditivo; sem ele, comportamento idêntico).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Leg `contract::tasks::db::db_` em PG18 fresco | 14 passed (fases novas: form aplicado persiste; form inválido 422 sem criar; pré-existentes intactos) | sim |
| 2 | `cargo test --workspace` + clippy/fmt/oráculo | exit 0; clippy 0; 15 pisos/162 | sim |
| 3 | `bun run check/lint/unit/build` | 0 erros; lint PASS; server 157 | sim |
| 4 | E2E local (arquivo tardio de import, 3 testes) | CSV com seletor ⇒ tarefa atribuída (assert no banco); captura depois inspecionada | sim |
| 5 | Tríade no PR: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |
