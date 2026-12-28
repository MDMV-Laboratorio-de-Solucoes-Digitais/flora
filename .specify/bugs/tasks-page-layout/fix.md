# Fix — tasks-page-layout

- `apps/frontend/src/routes/(app)/tasks/+page.svelte`:
  - trocar o grid de 2 colunas (`lg:grid-cols-2`) por layout empilhado (`flex flex-col gap-4`), com o painel de criação compacto em grid responsivo de campos (`md:grid-cols-2 xl:grid-cols-[...]`) e o painel do quadro em largura total (`min-w-0`, `data-testid="task-board-panel"`, `data-testid="task-create-panel"`).
  - manter header/atalhos com `flex-wrap` para não estourar em larguras médias; `min-h-full` no wrapper e padding responsivo (`p-4 sm:p-6`).
  - manter ids, labels, botões, handlers e condições de permissão existentes.
- `apps/frontend/src/lib/components/tasks/KanbanBoard.svelte`:
  - colunas deixam de ser `w-80 shrink-0` fixas e passam a `min-w-[260px] flex-1 basis-0` (com `min-w-0` no wrapper e `overflow-x-auto` no board), acomodando 3 colunas na largura útil em desktop e preservando scroll horizontal interno em telas estreitas.
  - título do cartão com `min-w-0 break-words` e badge de responsável com `max-w-[55%] truncate` + `title` para não espremer o layout.
- `apps/frontend/tests/e2e/tasks-layout.e2e.ts`: regressão Playwright 1400×900 (3 colunas dentro do board, sem scroll horizontal, painel de criação acima do quadro, sem overflow da página) + viewport 900×700 sem overflow da página + captura real antes/depois.
