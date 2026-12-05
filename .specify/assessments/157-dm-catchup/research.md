# Research - 157

`[EV]` HEAD `8c22b25eed`: `DmMessage.id` é UUIDv7; `list_messages_in_tx` já usa `ORDER BY created_at ASC, id ASC`; `WsClient` já re-assina no `open`; `mergeDmMessages` já deduplica e preserva ordem. Não há fonte externa decisória; sem migration/dependência. Pesquisa externa não executada: nenhuma decisão dependente.