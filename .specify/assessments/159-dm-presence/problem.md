# Assessment - 159: presença em DMs

## Problema

`/dms` não mostra se o par está conectado; usuário não sabe se pode esperar resposta. O hub já conhece sockets por organização; falta contagem de presença e evento.

## Evidência

`[EV]` HEAD `94cdd5fcf8`: `HubEnvelope` tem alvos Channel/Conversation; `handle_socket` entra/sai sem publicar presença; `WsClient` não tem listener de presença; header da conversa só mostra nome.

## Classificação

`IMPLEMENTACAO`: indicador Online/Offline observável, consumidor participante, sem migration.

## Fora de escopo

Presença persistida, multi-instância, status custom, digitação.