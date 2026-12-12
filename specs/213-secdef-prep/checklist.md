# Checklist 213 — SECURITY DEFINER prep

- [ ] Migration aplica em PG18 fresco (dev/CI sem roles pré-existentes) sem erro
- [ ] Sob `SET LOCAL ROLE flora_app`-equivalente sem GUC: funções retornam as linhas; SELECT direto nas tabelas retorna 0
- [ ] Owner das 7 funções = `flora_secdef`; `REVOKE ... FROM PUBLIC` efetivo (role sem grant recebe permission denied)
- [ ] Funções sem-segredo retornam `password_hash` NULL; função de password-auth retorna o hash semeado
- [ ] Chaves erradas (jti/subject/email/org inexistentes) retornam vazio, sem erro
- [ ] Legs `auth` (34) e `tenant_isolation` (10) verdes em PG18 fresco; nenhum assert afrouxado
- [ ] Pisos 9→10 em lockstep (`rust.yml` + `FLOORS`), oráculo PASS (167)
- [ ] Flip **não** executado: pool segue superuser/BYPASSRLS; startup check inalterado
