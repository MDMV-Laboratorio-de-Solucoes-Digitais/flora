# Test roadmap — 216 importação de tarefas em JSON (spec 198)

- Escopo/IDs: spec 198 FR-001…005 (metade "import" do par P1 import/export; export fechado nos ciclos 190/204) + abertura §3: #812 drenado como fila do SWE intocada (promoção combinada 214+215 já mergeada entre ciclos — verificado na abertura).
- Pré-condições: worktree própria de `github/dev@c98030e8f`; PG18 descartável p/ contratos.
- Superfícies: HTTP/CLI (sem UI — botão de import em JSON é follow-up frontend registrado).
- Rollback: revert do merge (rota aditiva; nenhum formato existente muda).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Leg `contract::tasks::db::db_` em PG18 fresco | 14 passed (novo JSON + CSV pré-existente intacto) | sim |
| 2 | `cargo test --workspace` | exit 0 | sim |
| 3 | fmt/clippy `-D warnings` + `check_gate_integrity.py` | PASS (piso tasks 14, total 162) | sim |
| 4 | Sondas read-only prod | `ok=true` 7/7 | sim |
| 5 | Tríade no PR: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |
