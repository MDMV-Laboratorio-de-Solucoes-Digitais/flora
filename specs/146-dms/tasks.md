# Tasks - 146: DMs 1:1 por organização

- [ ] **T001** `[146-dms]` Persistência: migration `20261202000001_dm_conversations.sql`, `models/dm.rs`, trait `DmRepository` e `PgDmRepository` (upsert idempotente do par, consultas scoped por org/participante).
- [ ] **T002** `[146-dms]` API: `routes/dms.rs` com os 4 endpoints (`GET/POST /dms`, `GET/POST /dms/{id}/messages`), 422 self/não-membro/conteúdo, 403 não-participante, limit 50/clamp 100; registrar o nest em `routes/mod.rs`.
- [ ] **T003** `[146-dms]` Contratos DB em `flora-tests/src/contract/dms.rs`: criação idempotente; lista escopada por participante; envio + listagem ascendente; self/não-membro 422; não-participante 403; conteúdo >10k rejeitado; piso `dms: 6` em `FLOORS` e leg no workflow.
- [ ] **T004** `[146-dms]` UI: `lib/api/dms.ts`, `routes/(app)/dms/+page.svelte` (lista, iniciar DM, histórico, composer, estados e acessibilidade) e chaves em `pt-BR.ts`; sonda de browser Alice/Bob + axe.
