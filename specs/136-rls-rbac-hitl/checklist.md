# Checklist — 136: rbac e hitl na transação tenant

- [x] R1 assessment aprovado (`Verdict: go`)
- [x] Issues R6 criadas (`#467`, `#468`, `#469`)
- [x] `*_in_tx` implementados sem `.unwrap()`/`.expect()` e com `clippy::pedantic` limpo
- [x] 9 handlers de `rbac.rs` e `hitl.rs` em `TenantTx` única (funções <= 100 linhas)
- [x] `contract::rbac` (6/6), `contract::hitl` (3/3), prova PG18 e `check_gate_integrity.py` verdes
