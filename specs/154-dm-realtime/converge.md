# Converge - 154: realtime de DMs

## 2026-12-04 - entrega local

- Hub tipado (`Channel`/`Conversation`) e evento `NewDirectMessage` com payload canônico de DM.
- WS: `SubscribeDm`/`UnsubscribeDm`, `DmSubscribed`/`DmUnsubscribed`, `NewDirectMessage`; assinatura validada por participante e organização.
- REST publica após commit; sem assinantes não falha; 201/DTO inalterados.
- Frontend: assinatura da conversa selecionada, dedupe por id, preview e mark-read; DM não entra no `messageStore` de canais.
- E2E: Alice e Bob em contextos separados; mensagem ao vivo sem reload; 4 passed (5.5m); 23 audits WCAG sem achados.
- Gates locais: fmt, clippy, 58 testes Rust, check/lint/120 unit/build.
- Pendências: checks remotos e ACR `[NV]`.