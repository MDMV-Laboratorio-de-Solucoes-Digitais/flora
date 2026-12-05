# Plan - 159

| Arquivo | Mudança |
|---|---|
| realtime.rs | PresenceTracker, HubTarget::Organization, PresenceChanged |
| websocket.rs | WS PresenceChanged, forward org, enter/leave publish, test |
| app_state.rs | presence field |
| websocket.ts | presence listeners/dispatch |
| dms page | peerOnline + header |
| pt-BR.ts | dms.online/offline |
| e2e | Alice sees Online/Offline |

Fluxo: socket connect -> tracker.enter -> publish org -> all sockets -> client listener -> header. Close -> leave -> offline. Sem schema. Rollback: reverter merge.