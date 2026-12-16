# Fix — lookup/insert de usuário via definer no add-member (2026-12-16)

## Mudanças

- `flora-core/src/repositories/user_repository.rs`:
  - `find_by_email_in_tx` passa a ler de `flora_lookup_user_by_email($1)`
    (mesma lista de colunas da variante pool, que já usava a definer);
  - `create_in_tx` passa a inserir via `flora_insert_user(...)`
    (função do #976), ainda sobre o executor transacional do chamador.
- Contrato novo `db_secdef_oidc_addmember_lookup_without_membership`
  em `tenant_isolation.rs`: controle negativo (SELECT direto invisível
  sob role app + GUC da org), lookup definer visível na mesma tx,
  insert definer na tx tenant-scoped e persistência pós-commit.
  Grants das 2 funções já entram por `grant_secdef_writes` (#976).
- Floors `tenant_isolation` 12 → 13 em `rust.yml` e no oráculo
  (total 172).

## Fora de escopo

- Nenhuma mudança de API/UI: os mesmos endpoints e payloads.
- `find_by_id_in_tx` e demais leituras tenant-scoped (alvos já são
  membros, visíveis pela policy) ficam como estão.
