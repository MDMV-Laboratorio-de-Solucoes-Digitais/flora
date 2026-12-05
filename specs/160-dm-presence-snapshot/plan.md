# Plan - 160

| Arquivo | Mudança |
|---|---|
| `flora-api/src/realtime.rs` | `PresenceTracker::is_online()` + teste unitário |
| `flora-api/src/routes/dms.rs` | `DmPresenceResponse` + `GET /{conversation_id}/presence` + rota |
| `flora-tests/src/contract/dms.rs` | contrato DB do snapshot + forbidden não participante |
| `scripts/ci/check_gate_integrity.py` + `.github/workflows/rust.yml` | floor dms 19 -> 20 (novo teste) |
| `apps/frontend/src/lib/api/dms.ts` | `getDmPresence()` |
| `apps/frontend/src/routes/(app)/dms/+page.svelte` | `refreshPresence()` no select/refresh |
| `apps/frontend/tests/e2e/seed-flow.e2e.ts` | prova snapshot (sai/volta /dms com Bob online) |

Fluxo: selecionar conversa -> GET presence (tenant+participant guard) -> header Online/Offline. Eventos WS continuam edge-triggered. Rollback: reverter merge; sem schema.
