# Test roadmap — 222 assignee_id no import de tarefas (spec 204)

- Escopo/IDs: spec 204 FR-001…004 (follow-up da spec 198) + abertura §3: delta de INBOX (tirateima) triado como dono alheio/SWE sem execução.
- Pré-condições: worktree própria de `github/dev@ead96c25c`; PG18 descartável p/ contratos.
- Superfícies: HTTP/CLI (payloads existentes omitem o campo; nenhuma UI muda).
- Rollback: revert do merge (campo opcional aditivo nos dois formatos).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Leg `contract::tasks::db::db_` em PG18 fresco | 14 passed (asserts estendidos CSV+JSON; piso intacto) | sim |
| 2 | `cargo test --workspace` | exit 0 | sim |
| 3 | fmt/clippy `-D warnings` + `check_gate_integrity.py` | PASS (162 pisos; tasks segue 14) | sim |
| 4 | Sondas read-only prod | `ok=true` 7/7 | sim |
| 5 | Tríade no PR: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |
