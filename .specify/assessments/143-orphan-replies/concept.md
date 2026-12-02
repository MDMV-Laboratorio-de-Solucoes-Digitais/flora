# Concept — 143: Respostas de thread visíveis após exclusão do pai

## Opção escolhida (frontend-only, sem mudança de dados)

- **Helper puro** (`apps/frontend/src/lib/utils/threadMessages.ts`):
  ```ts
  partitionThreadMessages(messages) -> { roots, repliesByParent, orphanReplies }
  ```
  `roots` = mensagens sem `threadId`; `repliesByParent` = mapa `parentId → respostas`; `orphanReplies` = respostas cujo `parentId` não está no conjunto de ids (pai excluído/ausente).
- **`ChatLayout.svelte`**: `const threads = $derived(partitionThreadMessages(messageStore.messages))`; o loop principal usa `threads.roots`; a aninhada usa `threads.repliesByParent.get(message.id)`. Após a lista, quando `orphanReplies.length > 0`, renderiza `<section aria-label="Respostas a mensagens excluídas">` com as respostas (autor, horário, selo `editada`, conteúdo), no mesmo estilo visual da thread, sem controles de edição/exclusão nesta fatia.
- **i18n**: `chat.orphanRepliesTitle` (“Respostas a mensagens excluídas”) e `chat.orphanRepliesHint` (“A mensagem original não está disponível neste histórico; estas respostas foram preservadas.”).
- **Testes**: Vitest `server` do helper (roots, mapa, órfãs, input vazio, órfã sem raiz e raiz sem resposta) e sonda de navegador (postar pai + resposta, excluir pai, ver a resposta na seção de órfãs, axe sem achados).
- **Drift documental do 141**: registrar correção append-only datada em `evidence.md`/`converge.md`/`plan.md` (contagem real 111; seletores reais `#message-edit-btn-<id>`/`#message-delete-btn-<id>`).
