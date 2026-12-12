# Validate — 229 IdP claim hardening (spec 211) (R4)

**Veredito: aprovado** (os 4 resíduos fechados com prova determinística).

- [x] FR-001: cada nome reservado (`sub/iss/aud/exp/nonce/email/email_verified/name`) é rejeitado pelo `validate()`; nome comum (`flora_org`) e ausente passam (units novas verdes).
- [x] FR-002: contrato claim-ausente agora assevera a row da sessão persistida com `organization_id` nil (leg `auth` 34/34).
- [x] FR-003: fase não-mapeada no mesmo contrato — claim presente sem org no DB ⇒ resposta sem `organization_id`, `next_step=select_or_create_organization`, claims nil, sessão nil.
- [x] FR-004: `login()` limpa `workspaceId` (unit nova no `AuthState.test.ts` verde no projeto `server`); `setOrganization`/`logout` já limpavam e seguem intactos.
- [x] FR-005: nenhum comportamento bem-sucedido muda — leg `auth` completa e units pré-existentes verdes sem afrouxamento de asserts; pisos inalterados (oráculo 166).
- [ ] CI remoto GREEN no head exato + ACR independente — pendentes até o PR.
- [NV] Timing-oracle por contagem de queries do resolver (aceito na ACR do 227; sem mudança neste ciclo); fluxo OIDC em browser.
