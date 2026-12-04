# Release - 151: Contagem de não lidos em DMs

- **Versão**: `0.27.0 -> 0.28.0` (MINOR)
- **Tipo**: funcionalidade (FR-001..FR-006)
- **Status**: proposto (tag e bump de manifestos ficam com o SWE)
- **Changelog**:
  - feat(dms): a listagem `GET /api/v1/dms` passa a expor `unread_count` por conversa, contando somente mensagens do par posteriores à última leitura do ator (`NULL` conta todas; conversas novas nascem `NULL`).
  - feat(dms): novo `POST /api/v1/dms/{conversation_id}/read` marca a conversa como lida para o ator (`204`), com `404` para cross-org/inexistente antes do `403` de não-participante, `clock_timestamp()` e isolamento entre participantes.
  - feat(dms): selo acessível de não lidas na lista de `/dms`, zerado ao abrir a conversa após o `204`; reload sem clique mantém o selo.
  - test(dms): 6 contratos DB cobrem contagem por par, `NULL`/vazio, leitura só do ator + idempotência, nova mensagem pós-leitura, `403` e `404`; floor `dms 11 -> 17`, total `112 -> 118`; e2e prova selo `1` → clique → `0` persistido.
- **Evidência**: `.specify/validations/151-dm-unread/evidence.md`; `validate.md`.
- **Rollback**:
  - Código: revert do merge em `dev`; a rota, o DTO, o cliente e a UI voltam ao estado anterior, e o código antigo ignora as colunas novas.
  - Schema: migration aditiva; reverter exige `DROP COLUMN participant_a_last_read_at, participant_b_last_read_at` em janela própria, preservando `dm_conversations`/`dm_messages`. O revert de código não exige o rollback imediato do schema.

## Mapeamento FR → tarefas

| FR | Entrega | Tarefa |
|---|---|---|
| FR-001 | Migration `20261204000001_dm_read_state.sql` (colunas `TIMESTAMPTZ` nulas + backfill `NOW()`); campos em `DmConversation` | T001 |
| FR-002 | `unread_count` na listagem, só mensagens do par após `last_read_at`, com `NULL` contando tudo | T002, T003 |
| FR-003 | `POST /read` `204`, `clock_timestamp()`, só a coluna do ator, idempotente | T002, T003 |
| FR-004 | `find_in_org_in_tx` (`404`) antes da participação (`403`), sem mutação em rejeição | T002, T003 |
| FR-005 | Selo acessível, `markDmRead`, marcação só em clique/abertura explícita, falha não fatal | T005 |
| FR-006 | 6 contratos DB, piso `dms 17`/total 118, e2e 7d, sem realtime | T004, T006 |
