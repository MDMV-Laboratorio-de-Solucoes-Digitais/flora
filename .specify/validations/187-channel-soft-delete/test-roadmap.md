# Test Roadmap — 187 channel soft-delete

Scope: FR-001..FR-005. Surfaces: HTTP (contratos) + migração do zero.

## Passos

1. Gates estáticos + oracle (floor conforme decisão do contrato).
2. `cargo test -p flora-tests contract::messaging -- --ignored --test-threads=1` em PG18 descartável (migrações do zero aplicam a nova) — soft-delete preserva linhas, restore round-trip, matriz inalterada.
3. Regressões: dms, websocket (canal apagado via WS), notifications, search.
4. Remoto: 4 required SUCCESS no head + ACR independente.

## Rollback

Reverter o merge; a migração é aditiva (colunas default false) — reverter código mantém as colunas inertes.
