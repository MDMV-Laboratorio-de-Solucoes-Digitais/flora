# Intake — 141: Gestão de mensagens do próprio autor e autoria escopada à organização

- **Slug**: `141-chat-ownership`
- **Data**: 2026-12-01
- **Origem**: auditoria direta do código em `github/dev@020766b719` (Bloco 2) + herança dos advisories do ACR do ciclo 140.
- **Problemas observados**:
  1. `flora-api/src/routes/channels.rs` já expõe `PATCH /api/v1/channels/{id}/messages/{msg_id}` (editar) e `DELETE` (excluir) restritos ao autor, e o frontend já trata `MessageUpdated`/`MessageDeleted` no WebSocket, mas `ChatLayout.svelte` só oferece `sendMessage`: o autor não consegue editar nem excluir pela UI (paridade API↔UI ausente).
  2. `MessageResponse` expõe `is_edited`, mas `toMessage` não mapeia o campo e a UI nunca sinaliza mensagem editada.
  3. `enrich_messages`/`enrich_single_message` resolvem `sender_name`/`sender_avatar_url` com `PgUserRepository::find_by_ids`/`find_by_id` **fora da `TenantTx` e sem juntar `memberships`**: uma linha legada/corrompida com `sender_id` de outra organização vaza o `display_name` (mesma classe do achado de tarefas corrigido no ciclo 140).
- **Apetite**: `small` — sem migration, sem dependência nova, sem mudança de contrato HTTP (a API já existe).
