# Research — 212 DM race hardening

Verificado em `github/dev@98f642b56b` (`apps/frontend/src/routes/(app)/dms/+page.svelte`):

- `catchUpConversation` (:513) guarda só `isLoadingMessages`; handlers de update/delete bufferizam quando `isLoadingMessages || isLoadingOlder` (fix do 226), mas o `finally` do catch-up limpa os buffers compartilhados e o merge final substitui a lista — sobreposição com load-older em voo perde/atropela.
- `loadOlderMessages` (:308) aplica+limpa buffers antes do `await tick()` de restauração de scroll; eventos que chegam durante o tick bufferizam e ninguém drena até o próximo catch-up/load. O preview da lista de conversas só é ressincronizado nos caminhos de load inicial/catch-up, não no apply bufferizado do load-older.
- Exclusão mútua parcial já existe por construção: durante `isLoadingMessages` o botão de load-older nem renderiza (branch de loading); falta só o sentido inverso (catch-up durante load-older), hoje desprotegido.
- `handleIncomingDm` anexa direto (sem buffer) — durante o load-older a mensagem nova entra no fim e o prepend deduplica por id; comportamento correto a preservar.
