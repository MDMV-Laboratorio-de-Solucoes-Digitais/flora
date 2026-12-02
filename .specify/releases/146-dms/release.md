# Release - 146: DMs 1:1 por organização (fatia REST)

- **Versão**: `0.26.3 -> 0.26.4` (patch)
- **Tipo**: funcionalidade (FR-001..FR-006)
- **Changelog**:
  - feat(dms): listar conversas diretas 1:1 por organização com nome/avatar do par, último preview e horário (`GET /api/v1/dms`).
  - feat(dms): obter-ou-criar conversa entre dois membros da organização com par ordenado e restrição única, rejeitando self e não-membro com `422` (`POST /api/v1/dms`).
  - feat(dms): enviar e listar mensagens da conversa (`POST`/`GET /api/v1/dms/{id}/messages`, limite padrão 50 e teto 100, ascendente, `422` para conteúdo vazio).
  - feat(dms): página `/dms` funcional no lugar do card de indisponibilidade.
  - fix(dms): isolamento por `organization_id` e checagem de participação, com `403` para não-participante e `404` para conversa fora da organização.
- **Rollback**: revert do merge em `dev`.
