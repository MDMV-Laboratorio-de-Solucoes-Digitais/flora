# Feature Specification: Rota de notificações na transação tenant (RLS Fase 0c)

**Feature Branch**: `feature/129-rls-notifications`

**Created**: 2026-11-30

**Status**: Draft

**Input**: Ciclo 129 — Fase 0c do RLS (ADR-0005 fail-closed, ADR-0006 rollout em duas etapas, canário 067): aplicar o wrapper `TenantTx` de 127 e as guardas `*_in_tx` de 128 à rota de notificações. Consumidor: membro autenticado que lista e marca notificações da própria organização.

## User Scenarios & Testing *(mandatory)*

### User Story 1 — Listar e marcar notificações dentro da transação tenant (Priority: P1)

Como membro autenticado de uma organização, quero listar e marcar como lidas apenas as notificações da minha organização, com todas as consultas executadas na mesma transação vinculada à minha sessão verificada, sem configuração de sessão e sem depender de policy em runtime.

**Why this priority**: é o valor central do incremento — estende o padrão já provado no slice `tasks` (127) e nas guardas BOLA (128) ao slice `notifications`, fechando a última rota tenant-scoped que ainda consulta o pool diretamente (`flora-api/src/routes/notifications.rs`).

**Independent Test**: exercitar os três handlers de `flora-api/src/routes/notifications.rs` (`GET /api/v1/notifications`, `POST /api/v1/notifications/{id}/read`, `POST /api/v1/notifications/read-all`) contra PostgreSQL 18 descartável com sessão de membro válida; inspecionar que o `set_config` é a primeira instrução da transação, que a verificação de membro e todas as consultas de notificação usam o mesmo executor e que nenhum `set_config` existe fora do wrapper.

**Acceptance Scenarios**:

1. **Given** sessão verificada da org A e membro dessa org, **When** `GET /api/v1/notifications` é chamado com `unread_only=false`, **Then** `find_by_user_and_organization_in_tx` roda dentro do `TenantTx` com `app.current_organization_id` fixado antes de qualquer outra instrução e só notificações da org A do usuário autenticado são devolvidas.
2. **Given** sessão verificada da org A e `unread_only=true`, **When** a listagem é chamada, **Then** `find_unread_by_user_and_organization_in_tx` filtra por `user_id`, `organization_id` e `is_read = false` na mesma transação, preservando o limite padrão 20 e o teto 100.
3. **Given** sessão verificada da org A, **When** `POST /api/v1/notifications/{id}/read` informa notificação da própria org e do próprio usuário, **Then** a busca `find_by_id_in_tx` e o `mark_as_read_in_tx` ocorrem na mesma transação, o GUC é reafirmado antes do `COMMIT` e a resposta é `204 No Content`.
4. **Given** sessão verificada da org A, **When** `POST /api/v1/notifications/read-all` é chamado, **Then** `ensure_user_in_org_in_tx` valida a associação e `mark_all_as_read_in_organization_in_tx` atualiza somente as notificações da org A na mesma transação.
5. **Given** erro em qualquer etapa após a abertura da transação (guarda BOLA, consulta, reafirmação ou commit), **When** o handler termina, **Then** `rollback()` é executado e o erro original é preservado na resposta via `flora_core::error::{Error, Result}`.

---

### User Story 2 — Isolamento fail-closed observável nos contratos DB de notificações (Priority: P2)

Como mantenedor, quero que os contratos DB de notificações provem que o GUC tenant escopo leitura e escrita, inclusive com GUC ausente ou de outra org, para que uma regressão de isolamento seja detectada automaticamente sem ativar RLS em produção.

**Why this priority**: torna o isolamento verificável e não vácuo; é a pré-condição para reaproveitar a prova descartável de 127 no slice de notificações (canário 067, Fase 2).

**Independent Test**: rodar somente os contratos ignorados `contract::notifications::db_` em PostgreSQL 18 descartável com as migrations aplicadas, sem tocar em runtime; a mutação da policy no DB descartável deve fazer a asserção cross-org falhar.

**Acceptance Scenarios**:

1. **Given** GUC da org A ativo, **When** um contrato consulta notificações da org A pelo wrapper, **Then** os IDs da própria org são retornados e os cenários existentes (`db_notifications_org_scoped_target_url_and_read_all`, `db_notification_create_is_idempotent_for_unread_dedup`) permanecem verdes.
2. **Given** GUC ausente, **When** o contrato consulta IDs existentes, **Then** zero linhas são retornadas (fail-closed, sem fallback permissivo).
3. **Given** GUC da org B, **When** o contrato consulta notificação da org A, **Then** zero linhas são retornadas e nenhum valor vaza para outra requisição.
4. **Given** policy permissiva temporária `USING (true)` no DB descartável, **When** o cenário cross-org é repetido, **Then** a asserção falha, provando que o teste não é vácuo; após restaurar a policy, o cenário volta a zero linhas.

---

### User Story 3 — Conservar a autoridade do gate e a API pública (Priority: P3)

Como mantenedor, quero que a migração não altere pisos do gate, contratos já existentes nem a forma das respostas HTTP, para que o merge continue exigindo a mesma cobertura e nenhum cliente seja quebrado.

**Why this priority**: protege a autoridade do gate (ADR-0003) e evita que uma mudança interna de transação vire mudança de contrato de API.

**Independent Test**: executar `python3 scripts/ci/check_gate_integrity.py` e conferir 11 legs / 92 pisos com `notifications=6`, nenhum `skipped` em required check, e comparar as DTOs de `NotificationResponse` antes e depois.

**Acceptance Scenarios**:

1. **Given** os seis contratos ignorados do leg `notifications`, **When** o oráculo do gate é executado, **Then** informa `gate-integrity: PASS` com 11 legs / 92 pisos e nenhum outro piso alterado.
2. **Given** a migração para `TenantTx`, **When** um cliente chama os três endpoints de notificações, **Then** status, corpo e `target_url` permanecem idênticos aos da versão anterior.

---

### Edge Cases

- GUC ausente ou vazio ⇒ `NULL` ⇒ zero linhas; GUC não-vazio e inválido ⇒ erro de cast (`invalid input syntax for type uuid`), fail-closed por erro, não por zero linhas.
- `X-Organization-ID` é seletor não autoritativo: nunca alimenta o GUC; a org vem apenas de `AuthExtractor::require_org()`.
- Sessão sem org, `jti` revogado ou usuário que não é membro da org: `ensure_user_in_org_in_tx` rejeita antes de qualquer leitura/escrita de notificação; lookup por `jti` e login precedem o GUC, então `users`/`organizations` ficam fora do canário.
- Notificação de outra org em `{id}`: `find_by_id_in_tx` não a retorna (ou a comparação `organization_id != org_id` falha) e o handler responde `Error::NotificationNotFound` sem vazar existência; notificação de outro usuário na mesma org responde `Error::Forbidden`.
- `reassert()` falhando antes do `COMMIT`: rollback e erro propagado; `commit()`/`rollback()` com erro DB mapeados por `Error::from_sqlx`.
- GUC deve ser local à transação (`set_config(..., true)`): não pode vazar após `commit`/`rollback` nem para outra conexão do pool; proibidos `SET`, `set_config(..., false)` e fallback permissivo.
- Políticas, `FORCE`, papéis e credenciais existem somente no DB descartável da prova; rollback exige `NO FORCE` seguido de `DISABLE ROW LEVEL SECURITY` e `DROP POLICY`.
- Sem dependências novas, sem `unwrap`/`expect`/`panic`/`unsafe`/`#[allow]`, sem migration de schema e sem mudança em required checks, deploy, proteção de branch ou frontend.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Os handlers de `flora-api/src/routes/notifications.rs` DEVEM abrir a transação tenant com `flora_core::rls::begin_tenant(&state.db_pool, org_id)` usando `org_id` obtido exclusivamente de `AuthExtractor::require_org()`, nunca de header ou de parâmetro não autenticado.
- **FR-002**: A verificação de associação DEVE usar `tenant::ensure_user_in_org_in_tx(&state, tx.executor(), org_id, user_id)`, substituindo a consulta direta de `PgMembershipRepository` ao pool; nenhuma guarda pode consultar o `db_pool` dentro do fluxo tenant.
- **FR-003**: Cada operação de notificação DEVE executar suas consultas no mesmo executor da transação, por variantes `*_in_tx` de `PgNotificationRepository` aceitando `&mut PgConnection`: `find_by_id_in_tx`, `find_unread_by_user_and_organization_in_tx`, `find_by_user_and_organization_in_tx`, `mark_as_read_in_tx` e `mark_all_as_read_in_organization_in_tx`, com a mesma ordem de parâmetros da trait `NotificationRepository` (identificadores, `Pagination` quando aplicável).
- **FR-004**: A listagem DEVE preservar `unread_only`, o limite padrão 20 e o teto 100, e manter os filtros por `user_id` e `organization_id`; o mapeamento para `NotificationResponse` (inclusive `target_url`) NÃO DEVE mudar.
- **FR-005**: `mark_as_read` DEVE rejeitar notificação de outra organização como `Error::NotificationNotFound` e de outro usuário como `Error::Forbidden`, usando somente dados lidos dentro da transação; `mark_all_as_read` DEVE limitar a atualização ao par `(user_id, org_id)` da sessão verificada.
- **FR-006**: Em caso de sucesso, o handler DEVE chamar `reassert()` antes de `commit()`; em qualquer erro, DEVE chamar `rollback()` preservando o erro original; falha de `reassert()` DEVE acionar rollback. Todos os erros DEVEM ser mapeados por `flora_core::error::Error::from_sqlx`.
- **FR-007**: O GUC `app.current_organization_id` DEVE ser estritamente local à transação: ausente/vazio resulta em zero linhas, inválido resulta em erro, e nenhum valor pode persistir após `commit`/`rollback` ou vazar entre requisições do pool.
- **FR-008**: Os contratos ignorados do leg `notifications` DEVEM continuar cobrindo criação idempotente, deduplicação de não lidas, escopo por org com `target_url`, `read_all` e os fluxos de reply/assignment; cenários de GUC ativo/ausente/cross-org DEVEM ser verificados na prova descartável, sem alterar o número de contratos do leg.
- **FR-009**: O piso `notifications` DEVE permanecer em 6 em `scripts/ci/check_gate_integrity.py` (`FLOORS`) e `.github/workflows/rust.yml` (`run_leg`), com 11 legs / 92 pisos no total; os demais dez pisos NÃO DEVEM mudar e nenhum required check PODE ser condicionado por flag.
- **FR-010**: Nenhuma policy, `FORCE`, role, credencial, migration, required check ou deploy DEVE ser aplicado em runtime; a prova RLS ocorre somente em DB descartável, com papéis sem `BYPASSRLS`.
- **FR-011**: Este incremento NÃO DEVE introduzir dependências novas nem alterar a API pública além da interna de repositório; `flora_core::error::{Error, Result}` e os lints `deny` do workspace permanecem aplicáveis.

### Key Entities *(include if feature involves data)*

- **`TenantTx` / `begin_tenant`**: wrapper de 127; primeira instrução fixa o tenant via `set_config(..., true)`, expõe `executor()`, `reassert()`, `commit()` e `rollback()`.
- **Sessão autenticada (`AuthExtractor::require_org()`)**: origem autoritativa do `organization_id` verificado; precede qualquer transação tenant.
- **GUC `app.current_organization_id`**: valor UUID local à transação usado pela expressão fail-closed `NULLIF(current_setting(..., true), '')::uuid` na prova descartável.
- **Variantes `*_in_tx` de `PgNotificationRepository`**: mesmo comportamento das operações da trait `NotificationRepository`, porém executadas no `&mut PgConnection` da transação tenant.
- **`ensure_user_in_org_in_tx`**: guarda BOLA de 128 que valida a associação usuário↔org dentro da mesma transação.
- **Notificação e contratos `db_*` do leg `notifications`**: seis contratos ignorados protegidos pelo piso 6 do gate.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Os seis contratos `contract::notifications::db_` passam em PostgreSQL 18 descartável, com zero linhas cross-org e zero vazamento de GUC entre requests.
- **SC-002**: `python3 scripts/ci/check_gate_integrity.py` informa `gate-integrity: PASS` com 11 legs / 92 pisos e piso `notifications` = 6, nenhum outro piso alterado e nenhum required check `skipped`.
- **SC-003**: `cargo fmt --all -- --check` e `cargo clippy --workspace --all-targets -- -D warnings` terminam com RC 0, sem novos `unsafe`, `unwrap`, `expect`, `panic` ou `#[allow]`.
- **SC-004**: A mutação com policy permissiva no DB descartável faz a asserção cross-org falhar; após restaurar a policy e aplicar `NO FORCE` + `DISABLE ROW LEVEL SECURITY` + `DROP POLICY`, as contagens voltam ao baseline registrado no roteiro.
- **SC-005**: Auditoria do código mostra uma única entrada de transação tenant (`begin_tenant`), nenhum `set_config` fora dela, nenhuma consulta de notificação ou associação feita diretamente no `db_pool` nos três handlers, e as guardas de `flora-api/src/tenant.rs` preservadas.
- **SC-006**: Os três endpoints devolvem os mesmos status e DTOs da versão anterior, inclusive `NotificationResponse.target_url`.
- **SC-007**: Nenhuma mudança em runtime, credenciais, deploy, configuração de branch, migrations ou frontend; CI remoto e ACR permanecem `[NV]` até execução pelo orquestrador.

## Assumptions

- PostgreSQL 18 descartável em porta livre, com as migrations de `flora-core/src/migrations/sql/` aplicadas e sem dado de produção; `FLORA_DATABASE__POSTGRES_URL` e `DATABASE_URL` apontam para o mesmo DB (sem registrar valores secretos).
- O wrapper de 127 e as guardas `*_in_tx` de 128 já existem e estão verificados; este ciclo apenas os reaproveita no slice `notificações` (Fase 0c).
- O filtro `WHERE organization_id = ?` da aplicação continua sendo a fronteira primária de isolamento; o wrapper é inofensivo sem policies e não autoriza promoção de RLS (ADR-0006 §3).
- Reaproveitam-se `AppState::db_pool`, `flora_core::error::{Error, Result}`, SQLx e Uuid já presentes; o projeto permanece edit-only neste ciclo, com gates executados pelo orquestrador.
- Os seis contratos ignorados do leg `notifications` são preservados: a prova GUC é acrescentada como cenário na instância descartável, sem elevar o piso do leg.
- SemVer, changelog e procedimento de rollback deste incremento DEVEM ser registrados em `specs/129-rls-notifications/release.md`, não neste spec.
- Resultados não observados permanecem `PENDENTE`/`[NV]` em `evidence.md`; este documento define critérios, não registra execução.
