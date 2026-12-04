# Tasks - 154: realtime de DMs

- [x] **T001** `[154-dm-realtime]` **Hub tipado e evento de DM** — em `flora-api/src/realtime.rs`, adicionar `HubTarget`, trocar `channel_id` por `target`, manter `HubEnvelope::new` como canal e adicionar `for_conversation`; adicionar `NewDirectMessage` e `DmMessageEventPayload`.
  - **Aceitação**: canais compilam sem mudança de chamada; payload serializa/deserializa com os 8 campos.

- [x] **T002** `[154-dm-realtime]` **Protocolo e assinatura no WebSocket** — em `flora-api/src/routes/websocket.rs`, adicionar `SubscribeDm`/`UnsubscribeDm`, `DmSubscribed`/`DmUnsubscribed`/`NewDirectMessage`, `dm_subscriptions`, validação por `find_for_participant_in_tx` e encaminhamento por alvo.
  - **Aceitação**: não participante recebe `FORBIDDEN`; eventos de canal e DM não se cruzam; revalidação existente permanece.

- [x] **T003** `[154-dm-realtime]` **Publicação no REST** — em `flora-api/src/routes/dms.rs`, publicar o evento de DM após `finish_tenant_tx`, sem alterar status/DTO.
  - **Aceitação**: 201 idêntico; sem assinantes não falha; evento construído com os dados da resposta.

- [x] **T004** `[154-dm-realtime]` **Cliente WS e listeners** — em `websocket.ts`, assinaturas de DM, reenvio no open, `onDmMessage`, envelope de DM fora do `messageStore`; exportar `toDmMessage`.
  - **Aceitação**: testes de subscribe/resubscribe/dispatch/cleanup; canal inalterado.

- [x] **T005** `[154-dm-realtime]` **Página de DMs** — assinar a conversa selecionada, upsert por id, preview/tempo, mark-read para o par, dedupe do eco REST.
  - **Aceitação**: sem reload; sem linha duplicada; troca de conversa desassina a anterior.

- [x] **T006** `[154-dm-realtime]` **Infra de dois usuários** — parâmetros de mint, sessão de Bob no seed, mint de `bob.json` no setup.
  - **Aceitação**: Alice e Bob validam no `/organizations`; seed reexecutável; `dev-mint` continua recusando produção.

- [x] **T007** `[154-dm-realtime]` **E2E realtime** — no smoke, Bob envia em contexto próprio; Alice vê a mensagem sem reload; captura.
  - **Aceitação**: um único artigo; sem reload; tempo dentro do timeout existente.

- [x] **T008** `[154-dm-realtime]` **Evidência, validação, release, converge e ACR** — registrar saídas reais, validar, release 0.30.0, converge append-only, ACR independente.
  - **Aceitação**: cada gate PASS/FAIL; rollback documentado; nenhum bloqueante.
