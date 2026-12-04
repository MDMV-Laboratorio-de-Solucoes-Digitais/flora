# Release - 150: Editar e excluir DMs do próprio autor

- **Versão**: `0.26.6 -> 0.27.0` (MINOR)
- **Tipo**: funcionalidade (FR-001..FR-006)
- **Status**: proposto (tag e bump de manifestos ficam com o SWE)
- **Changelog**:
  - feat(dms): autor pode editar a própria mensagem direta (`PATCH /api/v1/dms/{conversation_id}/messages/{message_id}`), com validação 1..10000 e selo “editada”.
  - feat(dms): autor pode excluir a própria mensagem direta (`DELETE`), com confirmação inline.
  - test(dms): 5 contratos DB cobrem autor, não-autor, cross-conversation, exclusão e não-participante; floor `dms 6 -> 11`, total `107 -> 112`.
- **Evidência**: `.specify/validations/150-dm-edit-delete/evidence.md`; `validate.md`.
- **Rollback**: revert do merge em `dev`; sem migration/dados.
