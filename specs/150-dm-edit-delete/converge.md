# Converge — 150: Editar e excluir DMs do próprio autor

- **Data**: 2026-12-03 · **Modo**: append-only (pós-implementação).

## Entregue vs. especificado

| Requisito | Entrega | Evidência |
|---|---|---|
| FR-001 | `PATCH /api/v1/dms/{conversation_id}/messages/{message_id}` edita a própria mensagem, com trim e 1..10000 | rotas/handlers em `dms.rs`; contrato `db_dm_edit_message_by_author` |
| FR-002 | `DELETE` remove a própria mensagem (hard delete, 204) | contrato `db_dm_delete_message_by_author` |
| FR-003 | Participante 403; mensagem fora da conversa/org 404; não-autor 403 | contratos de 403/404; handlers |
| FR-004 | Validação de conteúdo vazio/excedente em 422 sem mutação | contrato de edição inválida |
| FR-005 | UI mostra Editar/Excluir só ao autor, edição inline, confirmação, selo “editada” e preview recalculado | `dms/+page.svelte`; e2e 7c |
| FR-006 | 5 contratos DB, floor dms 11/112 e e2e enviar→editar→selo→excluir | evidência; gate 12/112 |

## Desvios e decisões

- Exclusão é hard delete; não há coluna/tombstone nem migration. Soft delete/tombstone fica fora desta fatia.
- A edição não reordena a conversa por atividade; apenas atualiza o conteúdo e `updated_at` da mensagem.
- O preview da conversa é atualizado no cliente; após exclusão do último item, vira `null` ou o anterior.
- Nenhum trait `DmRepository`, schema ou contrato HTTP existente foi alterado; apenas rotas novas e métodos inerentes.

## Pendências

- T007 (ACR independente) concluído: r1 `needs_changes` -> correções -> r2 `correct` (advisory P3 aceito).
- CI remoto, ACR pós-push e promoção são `[NV]`.
