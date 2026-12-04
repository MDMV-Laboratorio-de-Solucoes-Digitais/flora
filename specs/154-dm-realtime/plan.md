# Plan - 154: realtime de DMs

## Abordagem

Extensão aditiva do hub em processo e do WebSocket existentes. O REST continua sendo a autoridade; o socket apenas entrega o evento publicado após o commit. Nenhuma migration.

## Arquivos

| Arquivo | Mudança |
|---|---|
| `flora-api/src/realtime.rs` | `HubTarget`, `HubEnvelope.target`, `for_conversation`, `NewDirectMessage`, `DmMessageEventPayload` |
| `flora-api/src/routes/websocket.rs` | variantes `SubscribeDm`/`UnsubscribeDm`, `DmSubscribed`/`DmUnsubscribed`/`NewDirectMessage`, conjunto de DMs, validação de participante, encaminhamento por alvo |
| `flora-api/src/routes/dms.rs` | publicar `NewDirectMessage` após o commit do `post_message` |
| `apps/frontend/src/lib/api/websocket.ts` | assinaturas de DM, reenvio no open, listeners, envelope de DM fora do `messageStore` |
| `apps/frontend/src/lib/api/dms.ts` | exportar `toDmMessage` |
| `apps/frontend/src/routes/(app)/dms/+page.svelte` | assinar conversa selecionada, handler idempotente, preview/leitura |
| `flora-core/src/bin/flora-mint-session.rs` | parâmetros de usuário/jti/email para mint de Bob (dev-mint) |
| `scripts/dev-smoke-session.sql` | sessão pré-seleção de Bob |
| `apps/frontend/tests/e2e/seed.setup.ts`, `seed-flow.e2e.ts` | mint de Bob e prova de dois contextos |

## Fluxo

1. Bob envia `POST /dms/{id}/messages`.
2. O handler valida participante, insere e faz commit.
3. Depois do commit, publica `HubEnvelope { org, target: Conversation(id), NewDirectMessage }`.
4. Cada socket em `handle_socket` recebe do broadcast; revalida a sessão; `forward_hub_event` exige organização e `dm_subscriptions` com o id; envia `NewDirectMessage`.
5. O `WsClient` de Alice despacha para listeners de DM; a página faz upsert por `id`, atualiza a lista e marca leitura.

## Segurança

- Assinatura só passa com `find_for_participant_in_tx(org, conversation, user)`.
- O encaminhamento rejeita organização diferente e alvo não assinado.
- O evento contém apenas dados que o REST já devolve ao participante.
- O hub é best-effort; nenhuma decisão de autorização depende dele.

## Testes

- Unit backend: serialização das novas variantes.
- Unit frontend: subscribe/resubscribe, dispatch de DM, cleanup, isolamento do `messageStore`.
- E2E: Alice e Bob em contextos separados; Bob envia via UI; Alice vê sem reload; axe dos passos existentes permanece.
- Gates: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p flora-api`, frontend `check/lint/test:unit --run --project server/build`, e2e completo no CI.

## Riscos e mitigação

| Risco | Mitigação |
|---|---|
| Evento de DM chegar a socket de canal | alvo tipado + teste de serialização/encaminhamento |
| Vazamento entre organizações | filtro de organização antes do alvo |
| Duplicação REST + WS | dedupe por `id` no cliente |
| Publicação falhar | best-effort, REST já commitado; log no servidor |
| E2E instável por rate limit | mantém esperas existentes; Bob entra após o janela de 61 s |

## Rollback

Reverter o merge em `dev`; sem schema/dados. Clientes antigos ignoram `NewDirectMessage`/`DmSubscribed`; servidores antigos não publicam DM e o REST continua funcionando.
