# Validate — 226 paginação backward de DMs (spec 208) (R4)

**Veredito: aprovado** (caminhada backward provada em contrato DB + captura real pareada).

- [x] FR-001: `before` exclusivo retorna a página imediatamente anterior em ordem ascendente (contrato: 5 msgs, `limit=2` antes da 3ª ⇒ msgs 1–2; antes da 5ª ⇒ msgs 3–4).
- [x] FR-002: `before` inválido ⇒ 422 com `field=before` (contrato).
- [x] FR-003: `after`+`before` ⇒ 422 antes de abrir a transação (contrato).
- [x] FR-004: sem cursores e só `after` inalterados (24 contratos `dms` pré-existentes verdes sem afrouxamento; leg 25/25).
- [x] FR-005: mesma `TenantTx` e guard de participante — não-participante ⇒ 403 também com `before` (contrato); nenhuma migração no diff.
- [x] FR-006: UI exibe o botão só com página inicial cheia, prepend deduplicado por id, scroll restaurado após `tick()` e some no fim (capturas antes/depois inspecionadas; unit do helper no projeto `server`).
- [ ] CI remoto GREEN no head exato + ACR independente — pendentes até o PR.
- [NV] Outros formatos de paginação (offset, cursor composto) fora de escopo; typing/reaction/reply em DM sem requisito no repo.
