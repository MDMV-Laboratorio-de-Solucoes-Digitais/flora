# Validate - 155

**Veredito: aprovado para PR** (R4). Promoção `dev -> main` é decisão do SWE.

## Escopo
- Eventos update/delete no alvo Conversation; WS entrega só a assinantes.
- REST PATCH/DELETE publica após commit; 200/204/DTO inalterados.
- Cliente update/delete; página aplica badge e remoção/preview.
- E2E de dois usuários.

## Evidência
`evidence.md`: gates locais PASS; e2e 4 passed (6.7m); 23 audits WCAG; `20-dm-realtime-edit-delete.png`.

## Pendências
- Checks remotos `[NV]`; ACR `[NV]`; e2e remoto `[NV]`.

## Rollback
Reverter merge; sem schema/dados; clientes antigos ignoram eventos.