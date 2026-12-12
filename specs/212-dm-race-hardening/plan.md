# Plan 212 — DM race hardening

Base `github/dev@98f642b56b`. Arquivo único: `apps/frontend/src/routes/(app)/dms/+page.svelte`.

1. Declarar `catchUpDeferredFor` junto a `olderSeq`.
2. `catchUpConversation`: guarda de entrada `isLoadingOlder` ⇒ marca deferimento e retorna.
3. `loadOlderMessages`:
   - sucesso: após restauração de scroll, bloco síncrono de drenagem pós-tick (aplica buffers restantes, limpa, ressync de preview se drenou);
   - erro: captura scroll antes do banner, restaura compensado após `tick()`;
   - `finally` (token corrente): limpa flag e, havendo deferimento para a conversa visível, limpa a flag de deferimento e re-dispara o catch-up.
4. Verificação: bun install/check/lint/test:unit(server)/build; inspeção manual dos caminhos (sem corrida reproduzível em teste automatizado — races são timing-dependent; a prova é estrutural + suíte existente verde); oráculo intacto (sem diff Rust).
