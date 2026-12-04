# Validate - 154: realtime de DMs

**Veredito: aprovado para PR** (R4). A promoção `dev -> main` permanece decisão do SWE.

## Escopo validado

- Hub tipado e evento `NewDirectMessage` sem mudança de schema.
- Assinatura WS por participante/organização; encaminhamento por alvo.
- Publicação REST após commit, best-effort.
- Cliente WS com assinaturas de DM, reenvio no open e listeners.
- Página `/dms` com upsert por id, preview, leitura e dedupe.
- E2E de dois usuários (Alice/Bob) sem reload.

## Evidência

`evidence.md`: gates locais PASS; e2e 4 passed (5.5m); 23 audits WCAG sem achados; `19-dm-realtime.png`.

## Pendências

- Checks remotos do PR `[NV]` até o run.
- ACR independente `[NV]` até a revisão.
- E2E remoto `[NV]` até o CI.

## Rollback

Reverter o merge; sem schema/dados. Clientes antigos ignoram os novos tipos; REST permanece.