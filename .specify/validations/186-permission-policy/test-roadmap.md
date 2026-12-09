# Test Roadmap — 186 permission policy

Scope: FR-001..FR-005. Equivalence proof = full DB contract sweep unchanged.

## Passos

1. `grep -rn "const.*PERMISSIONS" flora-api/src` → nenhuma definição restante (só imports/usos); boards: grep da definição única em flora-core.
2. `cargo test -p flora-tests -- --ignored --test-threads=1` (todos os módulos) em PG18 descartável → tudo verde sem alteração de expectativas.
3. fmt/clippy --workspace -D warnings; oracle 138 inalterado; frontend check/lint/Vitest server.
4. Remoto: 4 required SUCCESS no head + ACR independente.

## Rollback

Reverter o merge em dev; comportamento idêntico nos dois sentidos.
