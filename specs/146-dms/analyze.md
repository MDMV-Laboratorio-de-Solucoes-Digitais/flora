# Analyze - 146: DMs 1:1 por organização

- Data: 2026-12-02 · Modo: somente leitura

## Cobertura FR

- FR-001 → T002/T004; FR-002 → T001/T002/T003; FR-003 → T001/T002/T003; FR-004 → T002/T003; FR-005 → T001/T002/T003; FR-006 → T004. Zero órfãos e zero requisito sem tarefa.

## Guardas de tenant

- `organization_id` presente nas duas tabelas e em toda consulta; org vem da sessão (`AuthExtractor`), nunca do corpo.
- Participação checada via `find_participant_conversation` dentro da `TenantTx` antes de listar/enviar; membro do par validado contra `memberships` da org no get-or-create.
- 403 e 422 não distinguem UUID inexistente de inacessível, evitando oráculo de existência.

## Schema drift

- `20261202000001_dm_conversations.sql` é nova e append-only; nenhuma migration existente é alterada.
- `dm_messages.organization_id` é denormalizado por design (mesmo padrão de `messages`); consistência garantida na escrita.
- Sem alteração de `messages`, `channels` ou RBAC.

## Conflitos

- Nenhum conflito de arquivo com o trabalho em curso; `routes/mod.rs`, `traits/repository.rs` e `pt-BR.ts` recebem apenas adições localizadas.
- `messaging` permanece com piso 11; o piso novo `dms: 5` não altera legs existentes.
