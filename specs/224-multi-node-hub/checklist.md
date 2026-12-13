# Checklist — 224 multi-node hub

- [x] Envelope serializável com `origin`; predicados here/elsewhere + round-trip testados
- [x] `publish_hub`/`subscribe_hub` no messaging (tópico `flora:hub:v1`), legado intocado
- [x] Relay out/in no AppState só quando messaging presente; handles no struct
- [x] Teste ignorado Valkey A→B verde localmente; predicados à prova de eco
- [x] Workspace + leg websocket verdes; oráculo 170; mono-nó inalterado
