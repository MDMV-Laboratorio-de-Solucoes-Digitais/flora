# Validação R4 — ciclo 136: rbac e hitl na transação tenant

- **Status**: PASS local; `[NV]` CI remoto no head do PR, ACR independente e promoção `dev -> main`.
- **Cobertura**: Todos os 9 handlers de `flora-api/src/routes/rbac.rs` e `require_hitl_operator` em `flora-api/src/routes/hitl.rs` executam sob `TenantTx` única por requisição (`begin_tenant` + `finish_tenant_tx`).
- **Higiene**: Nenhuma migration SQL aplicada; Argon2id e `HitlReceiptAdapter::emit` mantidos fora da transação; `rbac: 6`, `hitl: 3`, gate `93 total`.
