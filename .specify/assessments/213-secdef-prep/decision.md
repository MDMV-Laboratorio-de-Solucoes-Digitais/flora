# Decision — 213 SECURITY DEFINER prep

Veredito: go

- **Problema [EV]**: pré-requisito nomeado do ADR-0006 ausente — lookups pré-tenant quebrariam sob FORCE RLS/`flora_app` (0 linhas sem GUC); startup fail-closed atual impede o flip até existirem as funções definer.
- **Classificação**: `IMPLEMENTAÇÃO` (preparação) — capacidade nova e observável (lookups funcionam sob role `NOBYPASSRLS` sem GUC, provado por contrato) com consumidor nomeado; o flip em si permanece Tier-4/SE e **não** é executado aqui.
- **Score 80/20**: impacto 4 × confiança 3 × fechamento 2 × esforço⁻¹ 2 × risco⁻¹ 2 = **96/3125** (maior eleito; auditoria persistida 72, cursor tupla 72; races do 226 já entregues no 230; GOV sem candidato que passe o filtro — agregador/cargo-vet são decisão SE).
- **Consumidor nomeado:** SE/operador executando o passo 2 do ADR-0006 (flip do pool para `flora_app`), que hoje está bloqueado estruturalmente.
- **DoD:** migration aplicada em PG18 fresco + contrato `SET LOCAL ROLE` sem GUC verde (funções retornam, SELECT direto vazio, owner definer conferido, hash só na função de password-auth); legs `auth` + `tenant_isolation` verdes (regressão dos callers religados); tríade de merge (CI verde no head exato, evidência, ACR).
- **Rollback**: reverter o merge + migration reversa manual (append-only: as funções podem ser dropadas por migration compensatória; nenhum dado muda).
- **Fora de escopo**: flip de credencial/pool (Tier-4), wiring de escritas pool (create/revoke/assign_role — bloqueadores residuais documentados para o ciclo do flip), `find_by_id` do change-password, wildcard-admin.
