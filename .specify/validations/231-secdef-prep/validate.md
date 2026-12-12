# Validate — 231 SECURITY DEFINER prep (spec 213) (R4)

**Veredito: aprovado** (lookups pré-tenant provados sob role restrito sem GUC; flip não executado).

- [x] FR-001: migration cria as 7 funções `flora_lookup_*` definer com `search_path` fixo e `REVOKE ALL FROM PUBLIC`; aplica do zero em PG18 fresco via `run_migrations` (legs verdes no `flora_231`).
- [x] FR-002: variantes sem segredo retornam `password_hash` NULL (asserido no contrato); somente `flora_lookup_user_for_password_auth` retorna o hash semeado.
- [x] FR-003: owner das funções = `flora_secdef` (asserido via catálogo `pg_proc`/`pg_roles`); grants só a `flora_app` quando o role existe (bloco guardado) + seção autoritativa no bootstrap; role sem grant recebe permission denied (asserido).
- [x] FR-004: rewiring pool-only nos 6 métodos + método novo com call site único no password-login; variantes `_in_tx` e escritas intactos (diff inspecionado).
- [x] FR-005: contrato sob `SET LOCAL ROLE` sem GUC — diretos 0 linhas, funções resolvem, chaves erradas vazias (leg 10/10).
- [x] FR-006: regressão zero — leg `auth` 34/34 verde sobre os callers religados; startup check e pool inalterados (flip não executado).
- [ ] CI remoto GREEN no head exato + ACR independente — pendentes até o PR.
- [NV] Ordenação migration↔bootstrap em instalação de produção fresca com role da migration sem `CREATEROLE` (mitigado: bloco guardado nunca derruba o deploy + seção autoritativa do bootstrap; prova completa exige o ambiente do SE no flip).
