# Analyze 213 — SECURITY DEFINER prep (gate pré-implementação, read-only)

Cobertura FR→T:
- FR-001/FR-003 → T001 (7 funções com search_path fixo + REVOKE; bloco guardado cria role/owner/grants best-effort) + T003 (bootstrap autoritativo fecha a ordenação nos dois sentidos) ✓
- FR-002 → T001/T002 (funções de usuário sem hash com NULL constante; full-row só na de password-auth; novo método dedicado com call site único) ✓
- FR-004 → T002 (rewiring só nas variantes pool nomeadas; `_in_tx` e escritas intactos) ✓
- FR-005 → T004 (contrato com controle negativo + owner + grant-denied) ✓
- FR-006 → T005 (legs auth + tenant_isolation completas verdes; startup check e pool intocados) ✓

Consistência/segurança: o ponto crítico é a ownership — função definer owned por `flora_owner` (NOBYPASSRLS, sujeito a FORCE) reproduziria o problema; por isso role dedicado `flora_secdef BYPASSRLS` + prova de owner no contrato. `REVOKE ALL FROM PUBLIC` + grant só a `flora_app` mantém a superfície no role da aplicação (o mesmo que pós-flip lê as tabelas sob policy de membership); as funções de usuário sem-segredo evitam expor hashes aos caminhos OIDC/bootstrap. Risco residual `[NV]`: o role da migration em produção pode não ter `CREATEROLE`/`ALTER OWNER` — mitigado pelo bloco com NOTICE (nunca derruba deploy) + seção autoritativa no bootstrap rodado pelo SE como superuser, e pela prova em CI (superuser) do caminho feliz. Nenhum path colide com sessões preservadas.

Veredito: consistente — liberar para implement (T001→T006).
