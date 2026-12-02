# Checklist - 146: DMs 1:1 por organização

- [ ] FR-001..FR-006 mapeados em tarefas e testes.
- [ ] Migration append-only `20261202000001_dm_conversations.sql` com par ordenado único e RLS por `organization_id`.
- [ ] `organization_id` denormalizado em `dm_messages` e conferido em toda consulta.
- [ ] Participação verificada dentro da `TenantTx` (403) e membro da org validado no get-or-create (422).
- [ ] `limit` default 50, clamp 100, ordem ascendente.
- [ ] Conteúdo vazio/só espaços rejeitado com 422 antes do insert.
- [ ] `dms.ts` reutiliza `client.ts`; nenhuma URL hardcoded fora do cliente.
- [ ] `/dms` sem chaves `unavailable`, com estados de vazio/erro/carregando e labels acessíveis.
- [ ] 6 contratos DB novos e piso `dms: 6` alinhado entre workflow e `FLOORS` (107 total).
- [ ] Sonda de browser Alice/Bob cobre abrir DM, enviar, listar e axe.
- [ ] Rollback documentado: revert do merge remove tabelas/rotas e restaura o placeholder.
