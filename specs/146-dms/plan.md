# Plan - 146: DMs 1:1 por organização

## Arquivos

1. `flora-core/src/migrations/sql/20261202000001_dm_conversations.sql`: tabelas `dm_conversations` (par ordenado, `UNIQUE (organization_id, user_a_id, user_b_id)`, `CHECK (user_a_id < user_b_id)`) e `dm_messages` (FK, conteúdo 1..10000), índices e RLS por `organization_id`.
2. `flora-core/src/models/dm.rs` (+ `mod.rs`): `DmConversation`, `DmMessage`, `CreateDmMessageInput`, projeção da lista (par, preview, horário).
3. `flora-core/src/traits/repository.rs`: trait `DmRepository` com `find_or_create`, `list_for_user`, `find_participant_conversation`, `list_messages`, `create_message` e variantes `*_in_tx`.
4. `flora-core/src/repositories/dm_repository.rs` (+ `mod.rs`): `PgDmRepository` com upsert idempotente e consultas scoped por org/participante.
5. `flora-api/src/routes/dms.rs`: handlers dos 4 endpoints, validação de membro da org, 422 self/não-membro/conteúdo, 403 não-participante, `limit` default 50/clamp 100.
6. `flora-api/src/routes/mod.rs`: `pub mod dms;` e `.nest("/api/v1/dms", dms::create_dms_router())`.
7. `apps/frontend/src/lib/api/dms.ts`: tipos e funções `listDms`, `openDm`, `listDmMessages`, `sendDmMessage` sobre `client.ts`.
8. `apps/frontend/src/routes/(app)/dms/+page.svelte`: lista + seleção de membro + painel de mensagens + composer, estados e acessibilidade.
9. `apps/frontend/src/lib/i18n/pt-BR.ts`: remover `dms.unavailable*`/`dms.goToChannels` e adicionar chaves da tela.
10. `flora-tests/src/contract/dms.rs` (+ `mod.rs`): 6 contratos DB.
11. `.github/workflows/rust.yml` + `scripts/ci/check_gate_integrity.py`: leg `run_leg dms contract::dms::db_ 5` e piso `dms: 5` em `FLOORS`.

## Ordem de execução

T001 migration/modelos/trait/repositório → T002 rotas + registro → T003 contratos + pisos → T004 frontend (cliente, página, i18n) + sonda de browser/axe.

## Verificação

Contratos DB filtrados (Postgres 18), `check_gate_integrity.py`, gates de frontend (check/lint/test/build) e sonda de browser com Alice/Bob + axe.
