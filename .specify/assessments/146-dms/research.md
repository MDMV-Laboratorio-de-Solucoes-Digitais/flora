# Research - 146: DMs 1:1 por organização

## Evidência local

- **Schema**: migrations append-only em `flora-core/src/migrations/sql/` (última `20261122000001_bootstrap_wildcard_one_shot.sql`); RLS e isolamento por `organization_id` são padrão do projeto.
- **Tenancy**: rotas protegidas usam `begin_tenant(&state.db_pool, org_id)` + `TenantTx` (`flora-core/src/rls`, uso em `flora-api/src/routes/channels.rs`); o org vem da sessão, nunca de header.
- **Repositórios**: `PgMessageRepository` demonstra o padrão `pool` + métodos `*_in_tx` para validação dentro da transação tenant-bound; `traits/repository.rs` concentra as traits.
- **Rotas**: `routes/mod.rs` registra `nest("/api/v1/...")`; `channels.rs` já cobre `GET/POST` com `AuthExtractor`, `Error::Validation` (422) e `Error::Forbidden` (403).
- **Membros da org**: `GET /api/v1/roles/members` (`routes/rbac.rs`) lista membros; a UI pode reutilizá-lo para escolher o par.
- **Frontend**: cliente HTTP em `apps/frontend/src/lib/api/client.ts`; i18n único em `apps/frontend/src/lib/i18n/pt-BR.ts`; página atual é o placeholder de `/dms`.
- **Gates**: pisos em `scripts/ci/check_gate_integrity.py:FLOORS` e legs `run_leg` em `.github/workflows/rust.yml`; um novo filtro `contract::dms::db_` exige piso `dms` correspondente.

## Alternativas

1. **Canal privado por par** — rejeitada: mistura semântica de canais, exige participante em `channel` e não dá preview/par canônico.
2. **Tabela única `dm_messages` sem conversa** — rejeitada: sem identidade estável para listar conversas nem garantir idempotência.
3. **Duas tabelas (`dm_conversations` + `dm_messages`) com par ordenado único e `organization_id` denormalizado** — escolhida: idempotência por constraint, escopo por org e participação verificável em uma query.
4. **Realtime nesta fatia** — adiada: o contrato é REST; WebSocket fica para ciclo próprio.
