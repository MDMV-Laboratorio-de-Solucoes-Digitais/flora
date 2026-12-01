# Clarify — 140: Endurecimento do quadro de tarefas

- **Data**: 2026-12-01 · **Perguntas usadas**: 2 (máx. R3 = 3, uma por vez)

## Q1 — O que fazer com a atribuição legada cross-org?

- **Opções**: (a) remover a tarefa da resposta; (b) persistir `assignee_id = NULL`; (c) manter `assignee_id` e omitir apenas o nome.
- **Decisão**: (c). A linha continua visível/gerenciável pelo dono, o vazamento de `display_name` cessa e nenhuma escrita não solicitada acontece na leitura. A UI mostra `tasks.unknownAssignee`.

## Q2 — Como reverter o `<select>` sem recarregar a lista?

- **Opções**: (a) `loadTasks()` no `catch`; (b) o callback devolve `boolean` e o componente restaura o valor persistido.
- **Decisão**: (b). Sem requisição extra, determinístico e testável por função pura; `loadTasks()` continua apenas no caminho de sucesso.

## Registro

Nenhum requisito ficou ambíguo após `spec.md`; não houve terceira pergunta.
