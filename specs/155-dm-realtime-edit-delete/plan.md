# Plan - 155: realtime de edição/exclusão

## Arquivos

| Arquivo | Mudança |
|---|---|
| `flora-api/src/realtime.rs` | `DirectMessageUpdated`, `DirectMessageDeleted` |
| `flora-api/src/routes/websocket.rs` | variantes server, encaminhamento, testes de serialização |
| `flora-api/src/routes/dms.rs` | publicar após PATCH/DELETE |
| `apps/frontend/src/lib/api/websocket.ts` | envelopes + listeners update/delete |
| `apps/frontend/src/routes/(app)/dms/+page.svelte` | handlers de update/delete |
| `apps/frontend/tests/e2e/seed-flow.e2e.ts` | Bob edita e exclui; Alice observa |

## Fluxo

PATCH/DELETE -> valida participante/autor -> persiste -> commit -> publica `HubEnvelope::for_conversation` -> sockets com `dm_subscriptions` -> `WsServerMessage::DirectMessage*` -> listener -> upsert/remove + preview.

## Segurança

- Eventos só no alvo Conversation; `forward_hub_event` exige organização + assinatura.
- Delete payload não contém dados novos além do que o participante já podia listar.
- REST continua autoritativo; hub best-effort.

## Testes

- Unit backend: round-trip dos dois eventos.
- Unit frontend: dispatch update/delete, cleanup, isolamento do canal.
- E2E: Bob edita/exclui; Alice vê sem reload; axe existente.
- Gates: fmt/clippy/test Rust; check/lint/unit/build frontend; e2e remoto.

## Riscos

| Risco | Mitigação |
|---|---|
| Evento update/delete vazar | alvo + assinatura + teste |
| Duplicação no update | upsert por id |
| Preview errado no delete | recalcular do remanescente |
| Rate limit no e2e | mantém esperas existentes; poucas chamadas extras |

## Rollback

Reverter merge; sem schema/dados; clientes antigos ignoram os novos tipos.