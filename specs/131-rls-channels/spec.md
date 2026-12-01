# Feature Specification: Canais e mensagens na transação tenant (RLS Fase 0d)

**Feature Branch**: `feature/131-rls-channels`

**Created**: 2026-11-30

**Status**: Draft

**Input**: Ciclo 131 — Fase 0d do RLS (ADR-0005 fail-closed, ADR-0006 rollout em duas etapas): aplicar o wrapper `TenantTx` de 127 e as guardas `*_in_tx` de 128/129 ao slice de canais e mensagens. Consumidor: membro autenticado que lista canais, lista e publica mensagens, edita e apaga as próprias mensagens na organização da sessão verificada.

## Escopo e não-objetivos

**Escopo**: migrar os seis handlers de `flora-api/src/routes/channels.rs` (`list_channels`, `create_channel`, `list_messages`, `post_message`, `edit_message`, `delete_message`) para uma única transação tenant por handler, aberta por `flora_core::rls::begin_tenant(&state.db_pool, org_id)` com `org_id` vindo exclusivamente de `AuthExtractor::require_org()`. Acrescentar métodos inerentes `*_in_tx` (sem tocar nas traits de `flora-core/src/traits/repository.rs`) em `PgChannelRepository`, `PgMessageRepository` e `PgNotificationRepository`, e executar a notificação de resposta best-effort em transação tenant própria **após** o commit da mensagem.

**Consumidor**: membro autenticado (`AuthExtractor::require_org()` → `tenant::ensure_user_in_org_in_tx()` → `begin_tenant()` → variantes `*_in_tx` → `ChannelResponse`/`MessageResponse`).

**Rotas alcançadas**: `GET /api/v1/channels`, `POST /api/v1/channels`, `GET /api/v1/channels/{channel_id}/messages`, `POST /api/v1/channels/{channel_id}/messages`, `PATCH /api/v1/channels/{channel_id}/messages/{msg_id}`, `DELETE /api/v1/channels/{channel_id}/messages/{msg_id}`.

**Não-objetivos (fora de escopo)**:
- Policies, `FORCE ROW LEVEL SECURITY`, roles, credenciais ou migrations em runtime — a prova RLS existe apenas em PostgreSQL 18 descartável (ADR-0005 §3, ADR-0006 §1).
- Alterar DTOs, status HTTP, corpos de resposta, assinatura de rotas, required checks, proteção de branch, deploy ou frontend.
- Alterar as traits de `flora-core/src/traits/repository.rs`; apenas métodos inerentes são acrescentados.
- Enriquecimento de usuários (`users`) e lookup de `organizations` dentro da transação tenant: ambos permanecem fora do escopo RLS por ADR-0005 (§Decisão 1, ressalva de rollout) e rodam após o commit.
- Reordenar ou reescrever contratos `db_` existentes do leg `messaging`; o piso permanece 5.
- Dependências novas.

## User Scenarios & Testing *(mandatory)*

### User Story 1 — Operar canais e mensagens dentro da transação tenant (Priority: P1)

Como membro autenticado de uma organização, quero listar canais, listar e publicar mensagens e editar/apagar as minhas mensagens com todas as consultas executadas na mesma transação vinculada à minha sessão verificada, sem configuração de sessão persistente e sem depender de policy em runtime.

**Why priority**: é o valor central do incremento — estende o padrão já provado em `tasks` (127), nas guardas BOLA (128) e em `notifications` (129) ao último slice tenant-scoped que ainda consulta o pool diretamente (`flora-api/src/routes/channels.rs`).

**Independent Test**: exercitar os seis handlers contra PostgreSQL 18 descartável com sessão de membro válida; inspecionar que o `set_config` é a primeira instrução da transação, que todas as leituras/escritas de canal, mensagem e associação usam o mesmo executor, e que nenhum `set_config` existe fora do wrapper.

**Acceptance Scenarios**:

1. **Given** sessão verificada da org A e membro dessa org, **When** `GET /api/v1/channels?workspace_id=...` é chamado, **Then** a associação é validada por `PgMembershipRepository::find_by_user_and_organization_in_tx` no mesmo `TenantTx`, com `Error::Forbidden("Not a member")`, o workspace é lido e comparado a `org_id`, e `find_by_workspace_id_in_tx` devolve somente canais do workspace da org A.
2. **Given** sessão verificada da org A, **When** `POST /api/v1/channels` cria um canal com workspace da org A, **Then** `create_in_tx` insere `organization_id = org_id` na mesma transação e a resposta é `201 Created` com `ChannelResponse` inalterado.
3. **Given** sessão verificada da org A, **When** `POST /api/v1/channels` referencia workspace da org B, **Then** o handler responde `Error::Forbidden` sem executar escrita e a transação é revertida.
4. **Given** sessão verificada da org A, **When** `GET /api/v1/channels/{id}/messages` é chamado sem `after`, **Then** `find_by_id_in_tx` confirma o canal da org A e `find_by_channel_id_in_tx` pagina (limite padrão 50, teto 100) na mesma transação; as mensagens são enriquecidas após o commit.
5. **Given** sessão verificada da org A, **When** `GET .../messages?after=<id>` é chamado, **Then** `find_by_channel_id_after_in_tx` devolve o catch-up ascendente na mesma transação, preservando o comportamento anterior.
6. **Given** sessão verificada da org A, **When** `POST .../messages` publica conteúdo não vazio em canal da org A, **Then** `create_in_tx` persiste a mensagem, o commit ocorre, e a notificação de resposta (se houver `thread_id` e autor distinto) roda em transação tenant própria **após** o commit, com falha apenas registrada em `warn`.
7. **Given** sessão verificada da org A e mensagem própria não deletada, **When** `PATCH .../messages/{msg_id}` edita conteúdo não vazio, **Then** `find_by_id_in_tx` + `update_in_tx` ocorrem na mesma transação, `reassert()` precede o `commit()` e a resposta é `MessageResponse` inalterado.
8. **Given** sessão verificada da org A e mensagem própria, **When** `DELETE .../messages/{msg_id}` é chamado, **Then** `soft_delete_in_tx` e a releitura `find_by_id_in_tx` ocorrem na mesma transação e a resposta é `204 No Content`.

---

### User Story 2 — Isolamento fail-closed observável nos contratos DB de mensagens (Priority: P2)

Como mantenedor, quero que a prova descartável mostre que o GUC tenant escopa leitura e escrita, inclusive com GUC ausente ou de outra org, para detectar regressão de isolamento sem ativar RLS em produção.

**Why priority**: torna o isolamento verificável e não vácuo, pré-condição do canário 067 / Fase 2.

**Independent Test**: rodar somente os contratos ignorados `contract::messaging::db_` em PostgreSQL 18 descartável e executar a prova GUC ativo/ausente/cross-org; a mutação da policy no DB descartável deve fazer a asserção cross-org falhar.

**Acceptance Scenarios**:

1. **Given** GUC da org A ativo, **When** um contrato consulta canais/mensagens da org A pelo wrapper, **Then** os IDs da própria org são retornados e os cinco contratos existentes permanecem verdes.
2. **Given** GUC ausente ou vazio, **When** o contrato consulta IDs existentes, **Then** zero linhas são retornadas (fail-closed, sem fallback permissivo).
3. **Given** GUC da org B, **When** o contrato consulta canal/mensagem da org A, **Then** zero linhas são retornadas e nenhum valor vaza entre requisições do pool.
4. **Given** policy permissiva temporária `USING (true)` no DB descartável, **When** o cenário cross-org é repetido, **Then** a asserção falha, provando que o teste não é vácuo; após restaurar a policy, volta a zero linhas.

---

### User Story 3 — Conservar a autoridade do gate e a API pública (Priority: P3)

Como mantenedor, quero que a migração não altere pisos do gate, contratos existentes nem a forma das respostas HTTP, para que o merge continue exigindo a mesma cobertura e nenhum cliente seja quebrado.

**Why priority**: protege a autoridade do gate (ADR-0003) e evita que uma mudança interna de transação vire mudança de contrato de API.

**Independent Test**: `python3 scripts/ci/check_gate_integrity.py` informa 11 legs / 92 pisos com `messaging=5`; comparar DTOs antes/depois.

**Acceptance Scenarios**:

1. **Given** os cinco contratos ignorados do leg `messaging`, **When** o oráculo do gate é executado, **Then** informa `gate-integrity: PASS` com 11 legs / 92 pisos e piso `messaging` = 5, sem outro piso alterado.
2. **Given** a migração para `TenantTx`, **When** um cliente chama as seis rotas, **Then** status, corpo e campos de `ChannelResponse`/`MessageResponse` permanecem idênticos aos da versão anterior.

---

### Edge Cases

- GUC ausente ou vazio ⇒ `NULL` ⇒ zero linhas; GUC não-vazio e inválido ⇒ erro de cast (`invalid input syntax for type uuid`), fail-closed por erro e não por zero linhas.
- `X-Organization-ID`/`X-Workspace-ID` são seletores não autoritativos: nunca alimentam o GUC; a org vem apenas de `AuthExtractor::require_org()`.
- Sessão sem org ou `jti` revogado: `require_org()` falha antes de abrir a transação. Nas rotas que exigem associação (`list_channels`/`create_channel`), usuário que não é membro é recusado por `find_by_user_and_organization_in_tx` com `Error::Forbidden("Not a member")` antes de qualquer leitura/escrita de canal.
- Workspace de outra org: comparação `workspace.organization_id != org_id` responde `Error::Forbidden` e a transação é revertida; nenhum canal é criado.
- Canal de outra org em `{channel_id}`: `find_by_id_in_tx` não o retorna (ou a comparação `organization_id != org_id` falha) e o handler responde `Error::ChannelNotFound`/`Error::ChannelNotAccessible` conforme o caso atual, sem vazar existência.
- Mensagem de outro canal/org em `{msg_id}`: `Error::MessageNotFound`; mensagem de outro autor na mesma org: `Error::Forbidden`. Nenhuma dessas verificações pode depender de leitura fora da transação.
- `after` apontando para mensagem de outro canal: o cursor é aplicado apenas ao `channel_id` já validado; nenhum resultado cross-channel/cross-org.
- Notificação de resposta best-effort: pai deletado, de outra org, de outro canal ou do próprio autor ⇒ nenhuma notificação, sem erro. Falha ao abrir/commitar a transação de notificação ⇒ apenas `tracing::warn`, o `201 Created` da mensagem é preservado.
- `reassert()` falhando antes do `COMMIT`: rollback e erro propagado; `commit()`/`rollback()` com erro DB mapeados por `Error::from_sqlx`.
- GUC estritamente local à transação (`set_config(..., true)`): proibidos `SET`, `set_config(..., false)` e fallback permissivo; nada persiste após `commit`/`rollback` nem vaza para outra conexão do pool.
- Enriquecimento de autores (`users`) roda após o commit; `users`/`organizations` ficam fora do escopo RLS (ADR-0005).
- Sem dependências novas, sem `unwrap`/`expect`/`panic`/`unsafe`/`#[allow]`, sem migration de schema e sem mudança em required checks, deploy, proteção de branch ou frontend.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Os seis handlers de `flora-api/src/routes/channels.rs` DEVEM abrir a transação tenant com `flora_core::rls::begin_tenant(&state.db_pool, org_id)`, com `org_id` obtido exclusivamente de `AuthExtractor::require_org()` e nunca de header, query ou path não autenticado. **Aceite**: existe exatamente uma chamada `begin_tenant` por handler, nenhuma delas recebe `org_id` de outra fonte, e não há `set_config` fora do wrapper.

- **FR-002**: A verificação de associação de `list_channels` e `create_channel` DEVE usar `PgMembershipRepository::find_by_user_and_organization_in_tx` no executor da transação tenant (não no `db_pool`), preservando a semântica HTTP anterior: membro ausente responde `Error::Forbidden("Not a member")` (403), não um erro de validação. **Aceite**: nenhuma guarda de associação consulta o `db_pool` dentro do fluxo tenant, o status 403 permanece idêntico e `tenant::ensure_user_in_org_in_tx` não é usado nestas rotas (sua semântica é de `assignee_id`).

- **FR-003**: Cada handler DEVE executar todas as suas consultas de canal/mensagem no mesmo executor da transação tenant, por métodos inerentes `*_in_tx` que recebem `&mut PgConnection`, com a mesma assinatura/ordem de parâmetros das operações equivalentes da trait. **Aceite**: nenhum dos seis handlers chama `find_by_id`, `find_by_workspace_id`, `find_by_channel_id`, `find_by_channel_id_after`, `create`, `update` ou `soft_delete` diretamente no pool.

- **FR-004**: `PgChannelRepository` DEVE ganhar métodos inerentes `find_by_id_in_tx(executor, id)`, `find_by_workspace_id_in_tx(executor, workspace_id)` e `create_in_tx(executor, channel)`, preservando o SQL e o mapeamento atuais. **Aceite**: o SQL de seleção/inserção de `channels` e o `RETURNING` são idênticos aos da implementação da trait; as traits de `flora-core/src/traits/repository.rs` não são alteradas.

- **FR-005**: `PgMessageRepository` DEVE ganhar métodos inerentes `find_by_id_in_tx`, `find_by_channel_id_in_tx(executor, channel_id, pagination)`, `find_by_channel_id_after_in_tx(executor, channel_id, after_id, limit)`, `create_in_tx`, `update_in_tx` e `soft_delete_in_tx`, preservando o SQL, a ordenação (`created_at DESC, id DESC` para página; ascendente para catch-up), o filtro `is_deleted = false` na listagem e o comportamento atual de `soft_delete`. **Aceite**: `list_messages` sem `after` continua paginando com limite padrão 50 e teto 100; com `after`, continua ascendente; `PATCH`/`DELETE` continuam lendo e escrevendo na mesma transação.

- **FR-006**: `PgNotificationRepository` DEVE ganhar método inerente `create_in_tx(executor, notification)` com o mesmo comportamento conflict-safe/idempotente do `create` atual (dedup de não lidas; supressão não é erro). **Aceite**: a notificação de resposta é criada dentro de uma transação tenant própria e o retorno ausente (`Option`) continua aceito sem erro.

- **FR-007**: A notificação de resposta de `post_message` DEVE ser **best-effort** e ocorrer em transação tenant própria **após** o commit da mensagem: buscar o pai (`find_by_id_in_tx`), validar `is_deleted`, `organization_id`, `channel_id` e autor distinto, criar a notificação (`create_in_tx`), reafirmar e commitar; qualquer falha DEVE apenas emitir `tracing::warn` e nunca alterar o `201 Created`. **Aceite**: uma falha forçada na transação de notificação deixa a mensagem persistida e a resposta HTTP inalterada.

- **FR-008**: O enriquecimento de autores DEVE permanecer fora da transação tenant, executado após o commit via `PgUserRepository` sobre `users`; `users` e `organizations` NÃO DEVEM entrar no escopo RLS deste ciclo (ADR-0005). **Aceite**: nenhuma consulta a `users`/`organizations` usa o executor do `TenantTx`.

- **FR-009**: Em sucesso, cada handler DEVE chamar `reassert()` antes de `commit()`; em erro do handler após abrir a transação, o helper `finish_tenant_tx` DEVE executar `rollback()` preservando o erro original; falha de `reassert()` DEVE acionar rollback antes de qualquer commit. Falha de `commit()` é reportada como erro do handler (o driver já consumiu a transação). Todos os erros DEVEM ser mapeados por `flora_core::error::Error::from_sqlx`. **Aceite**: nenhum caminho de erro deixa a transação aberta; falha de `reassert` não chega ao `commit`.

- **FR-010**: O GUC `app.current_organization_id` DEVE ser estritamente local à transação: ausente/vazio resulta em zero linhas, inválido resulta em erro, e nenhum valor persiste após `commit`/`rollback` nem vaza entre requisições do pool. **Aceite**: proibidos `SET`, `set_config(..., false)` e qualquer fallback permissivo; a prova descartável confirma ativo >0, ausente = 0 e cross-org = 0.

- **FR-011**: A API pública NÃO DEVE mudar: mesmos status (`200`, `201`, `204`), mesmos corpos (`ChannelResponse` com `type`, `MessageResponse` com `sender_name`/`sender_avatar_url`/`thread_id`/`is_edited`/timestamps) e mesmas rotas/erros. **Aceite**: diff de DTOs vazio e contratos `messaging` existentes verdes sem edição de asserções.

- **FR-012**: O piso `messaging` DEVE permanecer em 5 em `scripts/ci/check_gate_integrity.py` (`FLOORS`) e `.github/workflows/rust.yml` (`run_leg`), com 11 legs / 92 pisos no total; os demais dez pisos NÃO DEVEM mudar e nenhum required check PODE ser condicionado por flag (ADR-0003/ADR-0006). **Aceite**: `gate-integrity: PASS`, `messaging=5`, total 92, nenhum `skipped` em required check.

- **FR-013**: Nenhuma policy, `FORCE`, role, credencial, migration, required check ou deploy DEVE ser aplicado em runtime; a prova RLS ocorre somente em DB descartável, com papéis sem `BYPASSRLS`. **Aceite**: `git diff` não toca migrations/policies/credenciais/workflows além do lockstep de floors, se houver.

- **FR-014**: Este incremento NÃO DEVE introduzir dependências novas nem `#[allow]`; os lints `deny` do workspace (`unsafe_code`, `missing_docs`, `missing_debug_implementations`, `unreachable_pub`, `unused_results`, `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `allow_attributes`, `unused_qualifications`, `explicit_auto_deref`, `needless_borrow`, `redundant_closure`) permanecem aplicáveis, com `///` em itens públicos e `#[must_use]` em APIs puras. **Aceite**: `cargo fmt --check` e `cargo clippy -D warnings` em RC 0, sem novos `#[allow]`.

### Key Entities

- **`TenantTx` / `begin_tenant`**: wrapper de 127; primeira instrução fixa o tenant via `set_config(..., true)`, expõe `executor()`, `reassert()`, `commit()` e `rollback()`.
- **Sessão autenticada (`AuthExtractor::require_org()`)**: origem autoritativa do `organization_id` verificado; precede qualquer transação tenant.
- **GUC `app.current_organization_id`**: UUID local à transação usado pela expressão fail-closed `NULLIF(current_setting(..., true), '')::uuid` na prova descartável.
- **Métodos `*_in_tx` de `PgChannelRepository`/`PgMessageRepository`/`PgNotificationRepository`**: mesmo comportamento das operações da trait correspondente, executados no `&mut PgConnection` da transação tenant.
- **`ensure_user_in_org_in_tx`**: guarda BOLA de 128 que valida a associação usuário↔org na mesma transação.
- **Canal, mensagem e notificação de resposta**: entidades persistidas; a notificação é efeito colateral best-effort, em transação separada e posterior.
- **Contratos `db_*` do leg `messaging`**: cinco contratos ignorados protegidos pelo piso 5 do gate.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Os cinco contratos `contract::messaging::db_` passam em PostgreSQL 18 descartável, com zero linhas cross-org e zero vazamento de GUC entre requests.
- **SC-002**: `python3 scripts/ci/check_gate_integrity.py` informa `gate-integrity: PASS` com 11 legs / 92 pisos, piso `messaging` = 5, nenhum outro piso alterado e nenhum required check `skipped`.
- **SC-003**: `cargo fmt --all -- --check` e `cargo clippy --workspace --all-targets -- -D warnings` terminam em RC 0, sem novos `unsafe`, `unwrap`, `expect`, `panic` ou `#[allow]`.
- **SC-004**: A mutação com policy permissiva no DB descartável faz a asserção cross-org falhar; após restaurar a policy e aplicar `NO FORCE` + `DISABLE ROW LEVEL SECURITY` + `DROP POLICY`, as contagens voltam ao baseline registrado no roteiro.
- **SC-005**: Auditoria do código mostra uma única entrada de transação tenant por handler, nenhum `set_config` fora dela, nenhuma consulta de canal/mensagem/associação diretamente no `db_pool` nos seis handlers, e as guardas de `flora-api/src/tenant.rs` preservadas.
- **SC-006**: As seis rotas devolvem os mesmos status, corpos e DTOs da versão anterior.
- **SC-007**: Nenhuma mudança em runtime, credenciais, deploy, configuração de branch, migrations ou frontend; CI remoto e ACR permanecem `[NV]` até execução pelo orquestrador.

## Riscos e mitigações

- **Risco**: transação mais longa por handler (inclui leitura de associação/workspace) elevar tempo de conexão. **Mitigação**: nenhuma chamada externa (realtime, enriquecimento) dentro da transação; `emit_event` e `enrich_*` ocorrem após o commit.
- **Risco**: `post_message` abrir uma segunda transação para a notificação e, em caso de erro de infraestrutura, duplicar conexões por request. **Mitigação**: a segunda transação é sequencial (após o commit da primeira), curta e best-effort; falha só gera `warn`.
- **Risco**: divergência entre os métodos `*_in_tx` e as implementações da trait (SQL/ordenação). **Mitigação**: copiar SQL/filtros exatamente; contratos existentes exercitam página, catch-up, autor e cross-org.
- **Risco**: regressão silenciosa de isolamento por teste vácuo. **Mitigação**: mutação com policy permissiva no DB descartável deve fazer o cenário cross-org falhar (SC-004).
- **Risco**: drift de floors por acrescentar contratos. **Mitigação**: nenhum contrato novo; piso `messaging` = 5 e total 92 em lockstep `FLOORS`↔`run_leg`.
- **Risco**: mudança acidental de resposta HTTP durante a refatoração. **Mitigação**: DTOs e mapeamentos intocados; FR-011/SC-006.

## Assumptions

- PostgreSQL 18 descartável em porta livre, com as migrations de `flora-core/src/migrations/sql/` aplicadas e sem dado de produção; `FLORA_DATABASE__POSTGRES_URL` e `DATABASE_URL` apontam para o mesmo DB (sem registrar valores secretos).
- O wrapper de 127 e as guardas `*_in_tx` de 128/129 já existem e estão verificados; este ciclo apenas os reaproveita no slice `channels/messages` (Fase 0d).
- O filtro `WHERE organization_id = ?` da aplicação continua sendo a fronteira primária de isolamento; o wrapper é inofensivo sem policies e não autoriza promoção de RLS (ADR-0006 §2).
- Reaproveitam-se `AppState::db_pool`, `flora_core::error::{Error, Result}`, SQLx e Uuid já presentes; o projeto permanece edit-only neste ciclo, com gates executados pelo orquestrador.
- Os cinco contratos ignorados do leg `messaging` são preservados: a prova GUC é acrescentada como cenário na instância descartável, sem elevar o piso do leg.
- SemVer, changelog e procedimento de rollback deste incremento são registrados no artefato de release do ciclo, não neste spec.
- Resultados não observados permanecem `PENDENTE`/`[NV]` no roteiro/evidência; este documento define critérios, não registra execução.

## Referências

- `docs/adr/0003-autonomous-merge-under-deterministic-gates.md`
- `docs/adr/0005-rls-multi-tenant-fail-closed.md`
- `docs/adr/0006-rollout-rls-sem-required-check-condicional.md`
- `specs/127-rls-tenant-tx/spec.md`, `specs/128-rls-tenant-guards/spec.md`, `specs/129-rls-notifications/spec.md`
- `flora-core/src/rls.rs`, `flora-core/src/repositories/task_repository.rs` (padrão `*_in_tx`), `flora-api/src/routes/notifications.rs` (padrão `begin_tenant`/`reassert`)
