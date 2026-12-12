# Shape — 212 DM race hardening

Superfície única: `apps/frontend/src/routes/(app)/dms/+page.svelte`.

1. Flag `catchUpDeferredFor` (string, conversa adiada) declarada junto a `olderSeq`.
2. `catchUpConversation`: entrada com `isLoadingOlder` ⇒ marca deferimento para aquela conversa e retorna (sem tocar buffers/lista); demais guardas intactas.
3. `loadOlderMessages`:
   - sucesso: após `tick()` + restauração de scroll, drenagem síncrona dos buffers acumulados na janela do tick (`applyDmMessageBuffers` + clear) seguida de ressync do preview da conversa quando houve drenagem (mesmo espelho do bloco `hasPending` do load inicial);
   - erro: captura `scrollHeight/scrollTop` antes de setar `messageActionError`; após `tick()`, restaura `scrollTop` compensado pelo delta de altura;
   - `finally` (token corrente): além de limpar `isLoadingOlder`, se houver catch-up adiado para a conversa visível, limpa a flag e re-dispara `catchUpConversation` uma vez.
4. Nenhuma mudança em helpers (`dmMessages.ts`), API ou i18n.
