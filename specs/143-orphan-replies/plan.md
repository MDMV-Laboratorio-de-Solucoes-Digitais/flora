# Plan — 143: Respostas de thread visíveis após exclusão do pai

## Arquitetura da Mudança

1. **`apps/frontend/src/lib/utils/threadMessages.ts`** (novo): `partitionThreadMessages` com tipos derivados de `Message`; sem mutação de entrada; preserva ordem recebida.
2. **`apps/frontend/src/lib/components/chat/ChatLayout.svelte`**: `const threads = $derived(partitionThreadMessages(messageStore.messages))`; laço principal por `threads.roots`; respostas por `threads.repliesByParent.get(message.id)`; nova seção de órfãs após o laço, com heading, dica e linhas de resposta (autor, horário, `editada`, conteúdo).
3. **`apps/frontend/src/lib/i18n/pt-BR.ts`**: `chat.orphanRepliesTitle`, `chat.orphanRepliesHint`.
4. **Testes**: `apps/frontend/tests/unit/thread-messages.test.ts` (novo); sonda de navegador com capturas em `.specify/validations/143-orphan-replies/captures/`.
5. **Docs**: `.specify/validations/141-chat-ownership/evidence.md` e `specs/141-chat-ownership/{converge,plan}.md` com correção append-only datada (corpo preservado; nota registra 111 e os seletores reais); artefatos do ciclo 143 (assessments, spec, tasks, analyze, test-roadmap, evidence, validate, release `0.26.0 -> 0.26.1`).

## Ordem

`T001` (helper + UI) → `T002` (testes/evidência) → `T003` (docs/PR). Sem backend.
