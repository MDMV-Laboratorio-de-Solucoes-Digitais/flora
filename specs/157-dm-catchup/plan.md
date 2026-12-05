# Plan - 157

| Arquivo | Mudança |
|---|---|
| `flora-core/src/repositories/dm_repository.rs` | `list_messages_after_in_tx` |
| `flora-api/src/routes/dms.rs` | `after` no query, handler escolhe variante |
| `apps/frontend/src/lib/api/dms.ts` | `listDmMessages(id, after?)` |
| `apps/frontend/src/lib/api/websocket.ts` | `onDmCatchup`, invocação no open |
| `apps/frontend/src/routes/(app)/dms/+page.svelte` | fetch after last + merge |
| `flora-tests/src/contract/dms.rs` | asserção `after` no teste existente |

Fluxo: open -> listener -> GET after last -> merge (atual + perdidos, dedupe) -> scroll. REST autoritativo; best-effort. Sem migration. Rollback: reverter merge.