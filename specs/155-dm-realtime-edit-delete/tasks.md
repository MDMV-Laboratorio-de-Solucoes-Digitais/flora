# Tasks - 155: realtime de edição/exclusão

- [x] **T001** `[155-dm-realtime-edit-delete]` **Eventos** — adicionar `DirectMessageUpdated`/`DirectMessageDeleted` em `realtime.rs`.
  - **Aceitação**: serializam com conversation_id + payload; canais não os recebem.
- [x] **T002** `[155-dm-realtime-edit-delete]` **WS** — variantes server, encaminhamento por alvo, testes de round-trip.
  - **Aceitação**: só assinantes DM; non-participante continua `FORBIDDEN`.
- [x] **T003** `[155-dm-realtime-edit-delete]` **REST** — publicar após PATCH/DELETE commitados, best-effort.
  - **Aceitação**: 200/204/DTO inalterados; sem assinantes não falha.
- [x] **T004** `[155-dm-realtime-edit-delete]` **Cliente** — listeners update/delete, dispatch, cleanup, testes.
  - **Aceitação**: update/delete não tocam `messageStore`; cleanup funciona.
- [x] **T005** `[155-dm-realtime-edit-delete]` **Página** — aplicar update (badge) e delete (preview), sem reload.
  - **Aceitação**: e2e de dois usuários; sem duplicação.
- [x] **T006** `[155-dm-realtime-edit-delete]` **E2E** — Bob edita e exclui; Alice observa; captura.
  - **Aceitação**: 4 passed; `20-dm-realtime-edit-delete.png`.
- [x] **T007** `[155-dm-realtime-edit-delete]` **Evidência/validação/release/converge/ACR**.
  - **Aceitação**: gates PASS/FAIL; rollback; ACR independente.