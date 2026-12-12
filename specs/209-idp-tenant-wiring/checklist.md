# Checklist 209 — IdP→tenant wiring

- [ ] Feature off (sem claim configurada): callback responde como hoje (nil + `select_or_create_organization`, sem `organization_id`)
- [ ] Claim configurada + presente + org mapeada + membership ⇒ sessão org-scoped, `organization_id` na resposta, `next_step=authenticated`
- [ ] Claim configurada + org mapeada sem membership ⇒ fallback nil idêntico (sem vazamento cross-tenant)
- [ ] Claim configurada mas ausente/branca/não-string no token ⇒ fallback nil
- [ ] Claim em branco na config ⇒ erro de validação no startup
- [ ] Erro de DB na resolução propaga (login falha), nunca degrada silenciosamente
- [ ] Password login/select/refresh inalterados (contratos existentes verdes)
- [ ] Frontend persiste `organization_id` quando presente; ausente ⇒ `null` como hoje
- [ ] Pisos `auth` 28→31 em lockstep; oráculo PASS
