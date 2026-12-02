# Intake — 143: Respostas de thread visíveis após exclusão do pai

- **Slug**: `143-orphan-replies`
- **Data**: 2026-12-02
- **Origem**: achado P2 do Agentic Code Review de promoção do ciclo 141 (`ACRPromo141`, PR #497): ao excluir uma mensagem que tem respostas de thread, as respostas continuam no banco e no store, mas são renderizadas apenas dentro do card do pai (`ChatLayout.svelte`), que some com a exclusão — as respostas ficam invisíveis, sem terem sido excluídas.
- **Problema observado**: `delete_message` faz soft-delete apenas da mensagem-alvo; as respostas (`thread_id` apontando para ela) permanecem ativas no banco e na API (`GET .../messages` as devolve). O frontend só itera `messages.filter((m) => !m.threadId)` e aninha `messages.filter((m) => m.threadId === parent.id)`; sem o pai, não há onde renderizar as respostas.
- **Apetite**: `small` — frontend-only; helper puro + seção de órfãs + testes; sem migration, sem contrato HTTP, sem backend.
- **Bônus**: corrigir o drift documental apontado pelo ACR do ciclo 141 (`evidence.md`/`converge.md` dizem 110 testes, o correto é 111; `plan.md` cita `#message-action-<id>` inexistente).
