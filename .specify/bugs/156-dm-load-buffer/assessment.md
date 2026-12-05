# Assessment - 156: buffer de DM perdido ao enviar durante listagem

- **Origem**: resíduo do ACR155 (`5bceb9228f`), P3.
- **Superfície**: `apps/frontend/src/routes/(app)/dms/+page.svelte`, `didLoadMessages`/`sendMessage`.
- **Reprodução**: Bob envia enquanto a lista da conversa ainda carrega; `sendMessage` incrementa `messageRequest`, invalida o fetch e descarta `pendingDmUpdates`/`pendingDmDeletes` acumulados; uma edição/exclusão recebida nesse intervalo não é reaplicada.
- **Impacto**: usuário que envia rápido após abrir a conversa pode ver conteúdo antigo até recarregar.
- **Classificação**: `CORRECAO`.