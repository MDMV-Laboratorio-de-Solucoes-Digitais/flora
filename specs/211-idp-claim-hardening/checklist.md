# Checklist 211 — IdP claim hardening

- [ ] Cada nome reservado (`sub/iss/aud/exp/nonce/email/email_verified/name`) é rejeitado pelo `validate()`; nome comum passa
- [ ] Contrato claim-ausente assevera sessão nil persistida
- [ ] Fase não-mapeada: claim presente sem org no DB ⇒ fallback nil completo (resposta/claims/sessão)
- [ ] `login()` limpa `workspaceId`; `setOrganization`/`logout` inalterados
- [ ] Leg `auth` verde sem afrouxar asserts pré-existentes; pisos inalterados (166)
- [ ] Nenhuma mudança de comportamento com feature off ou resolução bem-sucedida
