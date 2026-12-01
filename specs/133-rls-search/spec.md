# Feature Specification: Search na transação tenant (RLS Fase 0f)

**Feature Branch**: `feature/133-rls-search`

**Created**: 2026-12-01

**Status**: Draft

**Input**: Ciclo 133 — Fase 0f do RLS (ADR-0005 fail-closed, ADR-0006 rollout em duas etapas): aplicar o wrapper `TenantTx` de 127 e a guarda `find_by_user_and_organization_in_tx` de 128 ao handler de busca. Consumidor: membro autenticado que busca mensagens, tarefas e arquivos da organização da sessão verificada.

## Escopo e não-objetivos

**Escopo**: migrar o handler `search` de `flora-api/src/routes/search.rs` — rota `GET /api/v1/search` — para uma única transação tenant por request, aberta por `flora_core::rls::begin_tenant(&state.db_pool, org_id)` com `org_id` vindo exclusivamente de `AuthExtractor::require_org()`. A associação é validada por `PgMembershipRepository::find_by_user_and_organization_in_tx(tenant.executor(), auth.user_id, org_id)`, preservando `Error::Forbidden("Not a member")`. O helper `search_pg` passa a receber `&mut PgConnection` e executa as três consultas FTS (messages, tasks, files) no executor da transação, mantendo SQL, bindings (`$1` = `org_id`, `$2` = `query`, `$3` = `limit_i64`), `ORDER BY rank DESC, created_at DESC, id DESC`, `LIMIT $3`, merge sort e `truncate(limit)` idênticos. O contrato `flora-tests/src/contract/search.rs` é estendido com prova de binding de GUC, `reassert()` e ausência de vazamento pós-commit, sem criar funções `db_` novas.

**Consumidor**: membro autenticado (`AuthExtractor::require_org()` → `begin_tenant()` → `find_by_user_and_organization_in_tx()` → `search_pg(tenant.executor(), ...)` → `SearchResponse`).

**Rotas alcançadas**: `GET /api/v1/search`.

**Não-objetivos (fora de escopo)**:
- Policies, `FORCE ROW LEVEL SECURITY`, roles, credenciais ou migrations em runtime — a prova RLS existe apenas em PostgreSQL 18 descartável (ADR-0005 §3, ADR-0006 §1).
- Alterar DTOs (`SearchQuery`, `SearchResult`, `SearchResponse`), status HTTP, corpos de resposta, assinatura de rotas, required checks, proteção de branch, deploy ou frontend.
- Reativar ou tornar autoritativo o Meilisearch: `source: "postgres"` permanece o único backend autoritativo; `flora-search` e o perfil `search` do compose continuam dormentes e não autoritativos.
- Alterar as traits de `flora-core/src/traits/repository.rs`; nenhum método novo é necessário em `flora-core` (a guarda `find_by_user_and_organization_in_tx` já existe).
- Criar novas funções `db_` de contrato ou elevar o piso `search`; o piso permanece 8 e a prova nova é acrescentada ao corpo de teste existente.
- Mudar a semântica de query vazia, `limit` (default 20 / cap 50), normalização de `type` ou ordenação de resultados.
- Dependências externas novas, `#[allow]`, migration de schema, `PROGRESSO.md`, ledger ou qualquer path fora do escopo listado (a nota append-only em `.specify/memory/STATE.md` segue a convenção dos ciclos 128–132).

## User Scenarios & Testing *(mandatory)*

### User Story 1 — Buscar dentro da transação tenant (Priority: P1)

Como membro autenticado de uma organização, quero buscar mensagens, tarefas e arquivos com todas as consultas executadas na mesma transação vinculada à minha sessão verificada, sem configuração de sessão persistente e sem depender de policy em runtime.

**Why priority**: é o valor central do incremento — estende o padrão já provado em `tasks` (127), nas guardas BOLA (128), em `notifications` (129), em `channels/messages` (131) e em `workspaces` (132) ao slice de busca, que ainda consulta o `db_pool` diretamente em `search_pg`.

**Independent Test**: exercitar `GET /api/v1/search` contra PostgreSQL 18 descartável com sessão de membro válida; inspecionar que `set_config` é a primeira instrução da transação, que membership e as três consultas FTS usam o mesmo executor, e que nenhum `set_config` existe fora do wrapper.

**Acceptance Scenarios**:

1. **Given** sessão verificada da org A e membro dessa org, **When** `GET /api/v1/search?q=termo` é chamado, **Then** a membership é validada por `find_by_user_and_organization_in_tx` no mesmo `TenantTx`, as consultas FTS de messages/tasks/files rodam nesse executor e a resposta é `200 OK` com `SearchResponse` inalterado e `source: "postgres"`.
2. **Given** sessão verificada da org A, **When** `GET /api/v1/search?q=` (ou apenas espaços) é chamado, **Then** o handler responde `200 OK` com `query` trimada, `results: []` e `source: "postgres"`, sem executar nenhuma consulta FTS, finalizando a transação tenant com `reassert()` + `commit()`.
3. **Given** usuário autenticado que não é membro da org da sessão, **When** `GET /api/v1/search` é chamado, **Then** `find_by_user_and_organization_in_tx` retorna `None`, o handler responde `Error::Forbidden("Not a member")` (403) e a transação é revertida sem executar consulta FTS.
4. **Given** sessão verificada da org A e mensagens/tarefas/arquivos indexados na org A, **When** a busca é chamada com `q` que casa em cada entidade, **Then** os resultados trazem `type` `message`/`task`/`file`, `id` e `snippet` de até 200 caracteres, ordenados por `rank` desc, depois `created_at` desc, depois `id` desc, truncados em `limit`.
5. **Given** `limit` omitido, **When** a busca é chamada, **Then** o teto efetivo é 20; **Given** `limit=999`, **Then** o teto efetivo é 50; nenhum resultado excede o cap e nenhum status muda.
6. **Given** `type` com maiúsculas, plurais, CSV e espaços (ex.: `Messages,%20TASKS%20,files`), **When** a busca é chamada, **Then** a normalização (trim + lowercase + descarte de tokens vazios, aceitando singular e plural) permanece idêntica e filtra as entidades correspondentes.
7. **Given** `type=unknown,other`, **When** a busca é chamada, **Then** a resposta é `200 OK` com `results: []` (nenhum fallback permissivo).
8. **Given** sessão da org A e dados indexados na org B, **When** a busca é chamada, **Then** nenhum resultado da org B é retornado (`WHERE organization_id = $1` preservado no executor tenant).
9. **Given** registros com `is_deleted = true`, **When** a busca é chamada, **Then** eles permanecem excluídos (`is_deleted = false` preservado nas três consultas).

### User Story 2 — Isolamento fail-closed observável nos contratos DB de search (Priority: P2)

Como mantenedor, quero que a prova descartável mostre que o GUC tenant escopa a busca, inclusive com GUC ausente ou de outra org, e que nenhum valor vaza entre requisições, para detectar regressão de isolamento sem ativar RLS em produção.

**Why priority**: torna o isolamento verificável e não vácuo, pré-condição do canário 067 / Fase 2.

**Independent Test**: rodar somente os contratos ignorados `contract::search::db_` em PostgreSQL 18 descartável e executar a prova GUC ativo/ausente/cross-org; a mutação da policy no DB descartável deve fazer a asserção cross-org falhar.

**Acceptance Scenarios**:

1. **Given** GUC da org A ativo pelo wrapper, **When** o contrato consulta a GUC na transação, **Then** `current_setting('app.current_organization_id', true)` é igual ao UUID da org A, inclusive após `reassert()`, e os oito contratos existentes permanecem verdes.
2. **Given** commit da transação tenant, **When** o contrato drena as conexões ociosas do pool com `try_acquire` (após `yield` 5×, mantendo-as em um vetor), **Then** cada conexão tem `current_setting(..., true)` vazio/`NULL` e nenhum valor vaza entre requisições.
3. **Given** GUC ausente ou vazio, **When** o contrato consulta IDs existentes em `messages`/`tasks`/`files`, **Then** zero linhas são retornadas (fail-closed, sem fallback permissivo).
4. **Given** GUC da org B, **When** o contrato consulta dados indexados da org A, **Then** zero linhas são retornadas.
5. **Given** sessão da org A, **When** a busca por dados da org B é exercida via contrato, **Then** nenhum resultado alheio aparece e um `GET` subsequente pela sessão da org B confirma que os recursos da org B permanecem intactos (a busca é somente leitura).
6. **Given** policy permissiva temporária `USING (true)` no DB descartável, **When** o cenário cross-org é repetido, **Then** a asserção falha, provando que o teste não é vácuo; após restaurar a policy, volta a zero linhas.

### User Story 3 — Conservar a autoridade do gate e a API pública (Priority: P3)

Como mantenedor, quero que a migração não altere pisos do gate, contratos existentes nem a forma das respostas HTTP, para que o merge continue exigindo a mesma cobertura e nenhum cliente seja quebrado.

**Why priority**: protege a autoridade do gate (ADR-0003) e evita que uma mudança interna de transação vire mudança de contrato de API.

**Independent Test**: `python3 scripts/ci/check_gate_integrity.py` informa 11 legs / 92 pisos com `search=8`; comparar DTOs e rota antes/depois.

**Acceptance Scenarios**:

1. **Given** os oito contratos ignorados do leg `search`, **When** o oráculo do gate é executado, **Then** informa `gate-integrity: PASS` com 11 legs / 92 pisos e piso `search` = 8, sem outro piso alterado e sem `skipped` em required check.
2. **Given** a migração para `TenantTx`, **When** um cliente chama `GET /api/v1/search` com qualquer combinação válida de `q`, `type` e `limit`, **Then** status, corpo e campos de `SearchResponse` permanecem idênticos aos da versão anterior.

### Edge Cases

- Query apenas com espaços ⇒ `q.trim()` vazio ⇒ `200` com `results: []`; nenhuma consulta FTS é executada e a transação é finalizada normalmente (sem erro).
- `type` ausente, `type=` (vazio) ou `type=,,` ⇒ lista vazia ou `None` ⇒ todas as entidades incluídas (`include_type` atual).
- `type` com tokens desconhecidos apenas ⇒ resultado vazio com `200`; tokens conhecidos misturados com desconhecidos filtram somente os conhecidos.
- `limit=0` ⇒ `LIMIT 0` e `truncate(0)` ⇒ resposta vazia com `200`, comportamento atual preservado; `limit` alto é limitado a 50.
- GUC ausente ou vazio ⇒ `NULL` ⇒ zero linhas; GUC não-vazio e inválido ⇒ erro de cast (`invalid input syntax for type uuid`), fail-closed por erro e não por zero linhas.
- `X-Organization-ID`/`X-Workspace-ID` são seletores não autoritativos: nunca alimentam o GUC; a org vem apenas de `AuthExtractor::require_org()`.
- Sessão sem org ou `jti` revogado: `require_org()` falha antes de abrir a transação, com o mesmo mapeamento para `Error::Validation { field: "organization_id" }` de hoje.
- Membership ausente é verificada antes de qualquer consulta FTS; a resposta continua 403 `"Not a member"` (não 404 nem 422), com rollback.
- Query vazia não deve commitar escrita alguma; ainda assim chama `reassert()` antes do `commit()` para manter o contrato único de finalização.
- `reassert()` falhando antes do `COMMIT`: rollback e erro propagado; `commit()`/`rollback()` com erro DB mapeados por `Error::from_sqlx`.
- GUC estritamente local à transação (`set_config(..., true)`): proibidos `SET`, `set_config(..., false)` e fallback permissivo; nada persiste após `commit`/`rollback` nem vaza para outra conexão do pool.
- `search_pg` recebe `&mut PgConnection`: o empréstimo do executor termina antes de `finish_tenant_tx`, sem mover a transação nem abrir segundo checkout.
- Sem dependências externas novas, sem `unwrap`/`expect`/`panic`/`unsafe`/`#[allow]`, sem migration de schema e sem mudança em required checks, deploy, proteção de branch ou frontend.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O handler `search` de `flora-api/src/routes/search.rs` DEVE abrir a transação tenant com `flora_core::rls::begin_tenant(&state.db_pool, org_id)`, com `org_id` obtido exclusivamente de `AuthExtractor::require_org()` e nunca de header, query ou path não autenticado. **Aceite**: existe exatamente uma chamada `begin_tenant` no handler, ela não recebe `org_id` de outra fonte, e não há `set_config` fora do wrapper.

- **FR-002**: A verificação de associação DEVE usar `PgMembershipRepository::find_by_user_and_organization_in_tx(tenant.executor(), auth.user_id, org_id)` no executor da transação tenant (não no `db_pool`), preservando a semântica HTTP anterior: membro ausente responde `Error::Forbidden("Not a member")` (403). **Aceite**: a membership é validada exatamente uma vez por request, antes de qualquer consulta FTS; a falha executa `rollback()` e propaga o erro original.

- **FR-003**: O helper `search_pg` DEVE passar a receber `&mut PgConnection` (sem `&AppState`) e executar as três consultas FTS de `messages`, `tasks` e `files` nesse executor, preservando literalmente SQL, CTE `q`, `websearch_to_tsquery`/`plainto_tsquery`, bindings (`$1` = `org_id`, `$2` = `query`, `$3` = `limit_i64`), filtros (`organization_id`, `is_deleted = false`, `tsq` não nulo/não vazio, `search_tsv @@ tsq`), `ORDER BY rank DESC, created_at DESC, id DESC` e `LIMIT $3`. **Aceite**: nenhuma consulta de busca usa o `db_pool`; a assinatura é a única mudança estrutural do helper.

- **FR-004**: A agregação de resultados DEVE permanecer idêntica: `SearchResult` com `type` (`message`/`task`/`file`), `id` em string e `snippet` de até 200 caracteres via `regexp_replace`/`left`; merge sort por `rank` (`total_cmp` desc), `created_at` desc e `id` desc; `truncate(limit as usize)`; `source: "postgres"`. **Aceite**: a ordem e o truncamento observados nos contratos existentes não mudam e nenhum campo do DTO é alterado.

- **FR-005**: A normalização de `type` e o limite DEVEM ser preservados: `limit = params.limit.unwrap_or(20).min(50)`; `types` por `split(',')`, `trim`, `to_lowercase` e descarte de tokens vazios; `include_type` aceitando singular/plural (`message`/`messages`, `task`/`tasks`, `file`/`files`), `None`/lista vazia ⇒ todas, tokens desconhecidos ⇒ nenhum. **Aceite**: os cenários de normalização e cap `<= 50` continuam verdes.

- **FR-006**: Query vazia após `trim` DEVE responder `200 OK` com `query` trimada, `results: []` e `source: "postgres"`, sem executar consulta FTS e sem alterar a ordem das checagens (membership antes da query vazia). **Aceite**: `q=`, `q=   ` e ausência de resultados retornam `200` com array vazio.

- **FR-007**: Em sucesso — inclusive no caminho de query vazia — o handler DEVE chamar `reassert()` antes de `commit()`; em erro após abrir a transação, o helper local `finish_tenant_tx` (copiado de `flora-api/src/routes/channels.rs`) DEVE executar `rollback()` preservando o erro original; falha de `reassert()` DEVE acionar rollback antes de qualquer commit. Todos os erros DEVEM ser mapeados por `flora_core::error::Error::from_sqlx`. **Aceite**: nenhum caminho de erro deixa a transação aberta; falha de `reassert` não chega ao `commit`; o helper é local ao módulo, não um utilitário compartilhado.

- **FR-008**: O GUC `app.current_organization_id` DEVE ser estritamente local à transação: ausente/vazio resulta em zero linhas, inválido resulta em erro, e nenhum valor persiste após `commit`/`rollback` nem vaza entre requisições do pool. **Aceite**: proibidos `SET`, `set_config(..., false)` e qualquer fallback permissivo; a prova descartável confirma binding, reassert, ausência pós-commit e cross-org = 0.

- **FR-009**: O contrato `flora-tests/src/contract/search.rs` DEVE ser estendido sem criar funções `db_` novas: os oito testes ignorados existentes (`db_search_pg_fallback_returns_matching_message`, `db_search_empty_query_and_type_filter_behavior`, `db_search_tenant_isolation_and_deleted_excluded`, `db_search_pg_fallback_returns_tasks_and_files`, `db_search_pg_fallback_tasks_files_tenant_and_deleted_isolation`, `db_search_pg_fallback_type_normalization_and_limit_bounds`, `db_search_pg_authoritative_with_meilisearch_configured`, `db_search_pg_matches_hyphenated_names`) são mantidos, e a prova nova é um helper (não um teste) `assert_tenant_guc_bound_and_not_leaked(state, org_id)` com binding da GUC, `reassert()` e ausência de vazamento pós-commit (drenar conexões ociosas com `try_acquire` enquanto mantidas), chamado a partir do corpo de `db_search_tenant_isolation_and_deleted_excluded` (que passa `state.clone()` para `search_app` para manter o `state` disponível ao helper). **Aceite**: o filtro `contract::search::db_` continua selecionando exatamente 8 testes; nenhuma função de teste `db_` nova; asserções existentes não são removidas nem afrouxadas.

- **FR-010**: O piso `search` DEVE permanecer em 8 em `scripts/ci/check_gate_integrity.py` (`FLOORS`) e no `run_leg search contract::search::db_ 8` de `.github/workflows/rust.yml`, com 11 legs / 92 pisos no total; os demais dez pisos NÃO DEVEM mudar e nenhum required check PODE ser condicionado por flag (ADR-0003/ADR-0006). **Aceite**: `gate-integrity: PASS`, `search=8`, total 92, nenhum `skipped` em required check.

- **FR-011**: Nenhuma policy, `FORCE`, role, credencial, migration, required check ou deploy DEVE ser aplicado em runtime; a prova RLS ocorre somente em DB descartável, com papéis sem `BYPASSRLS`. **Aceite**: `git diff` não toca migrations/policies/credenciais/workflows.

- **FR-012**: A API pública NÃO DEVE mudar: rota `GET /api/v1/search`, status (`200`, `403`), corpo `SearchResponse` (`query`, `results` com `type`/`id`/`snippet`, `source`) e comportamento de `type`/`limit`/query vazia. **Aceite**: diff de DTOs e de `create_search_router` vazio; contratos `search` existentes verdes sem enfraquecer asserções.

- **FR-013**: Este incremento NÃO DEVE introduzir dependências externas novas nem `#[allow]`; os lints `deny` do workspace (`unsafe_code`, `missing_docs`, `missing_debug_implementations`, `unreachable_pub`, `unused_results`, `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `allow_attributes`, `unused_qualifications`, `explicit_auto_deref`, `needless_borrow`, `redundant_closure`) permanecem aplicáveis. **Aceite**: `cargo fmt --check` e `cargo clippy --workspace --all-targets -- -D warnings` em RC 0, sem novos `#[allow]` e sem linha nova em `Cargo.lock` por dependência externa; o `#[expect(clippy::too_many_lines)]` existente em `search_pg` só permanece se ainda justificado pela estrutura inalterada.

- **FR-014**: O diff do ciclo DEVE ficar restrito a `flora-api/src/routes/search.rs`, `flora-tests/src/contract/search.rs`, `specs/133-rls-search/spec.md`, `.specify/validations/133-rls-search/test-roadmap.md` e, se aplicável, à nota append-only em `.specify/memory/STATE.md` (convenção dos ciclos 128–132); `PROGRESSO.md`, ledger, `Cargo.toml`/`Cargo.lock`, workflows, migrations e frontend NÃO DEVEM ser editados. **Aceite**: `git status --short` mostra apenas esses paths, sem linhas novas em `Cargo.lock` por crate externo.

### Key Entities

- **`TenantTx` / `begin_tenant`**: wrapper de 127; primeira instrução fixa o tenant via `set_config(..., true)`, expõe `executor()`, `reassert()`, `commit()` e `rollback()`.
- **Sessão autenticada (`AuthExtractor::require_org()`)**: origem autoritativa do `organization_id` verificado; precede qualquer transação tenant.
- **GUC `app.current_organization_id`**: UUID local à transação usado pela expressão fail-closed `NULLIF(current_setting(..., true), '')::uuid` na prova descartável.
- **`find_by_user_and_organization_in_tx`**: guarda de associação de 128, reutilizada aqui para responder 403 "Not a member" na mesma transação.
- **`search_pg(&mut PgConnection, ...)`**: executor único das três consultas FTS de `messages`/`tasks`/`files`; somente leitura.
- **`SearchQuery`/`SearchResult`/`SearchResponse`**: DTOs públicos preservados (`q`, `type`, `limit`; `type`, `id`, `snippet`; `query`, `results`, `source`).
- **Contratos `contract::search::db_*`**: oito contratos ignorados protegidos pelo piso `search` = 8 do gate.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Os oito contratos `contract::search::db_` passam em PostgreSQL 18 descartável, com zero resultados cross-org e zero vazamento de GUC entre requests.
- **SC-002**: `python3 scripts/ci/check_gate_integrity.py` informa `gate-integrity: PASS` com 11 legs / 92 pisos, piso `search` = 8, nenhum outro piso alterado e nenhum required check `skipped`.
- **SC-003**: `cargo fmt --all -- --check` e `cargo clippy --workspace --all-targets -- -D warnings` terminam em RC 0, sem novos `unsafe`, `unwrap`, `expect`, `panic` ou `#[allow]`.
- **SC-004**: A mutação com policy permissiva no DB descartável faz a asserção cross-org falhar; após restaurar a policy e aplicar `NO FORCE` + `DISABLE ROW LEVEL SECURITY` + `DROP POLICY`, as contagens voltam ao baseline registrado no roteiro.
- **SC-005**: Auditoria do código mostra uma única entrada de transação tenant por request, nenhum `set_config` fora dela, nenhuma consulta FTS no `db_pool` e `search_pg` com assinatura `&mut PgConnection`.
- **SC-006**: A rota devolve os mesmos status, corpos e DTOs da versão anterior; query vazia, normalização de `type`, default/cap de `limit` e exclusão de `is_deleted` permanecem idênticos.
- **SC-007**: Nenhuma mudança em runtime, credenciais, deploy, configuração de branch, migrations ou frontend; CI remoto e ACR permanecem `[NV]` até execução pelo orquestrador.

## Riscos e mitigações

- **Risco**: alterar SQL, bindings ou ordenação ao trocar o executor, mudando resultados. **Mitigação**: copiar as três consultas e o merge sort literalmente, mudando apenas `state.db_pool.as_ref()` para o `&mut PgConnection` recebido; os oito contratos existentes exercitam FTS, ordenação, normalização de tipo, cap de limite e isolamento.
- **Risco**: empréstimo do executor (`tenant.executor()`) conflitar com `finish_tenant_tx(tenant, …)` ou exigir segundo checkout. **Mitigação**: `search_pg` devolve `Vec` possuído e o empréstimo termina no escopo; a transação é consumida uma única vez por `finish_tenant_tx`.
- **Risco**: mover a membership para dentro da transação mudar ordem de erros (403 vs. 422) ou status. **Mitigação**: manter membership como primeira operação após `begin_tenant`, antes da query vazia; manter `Error::Forbidden("Not a member")` e o mapeamento de `require_org()` intocados.
- **Risco**: query vazia deixar transação aberta ou commitar sem `reassert`. **Mitigação**: o caminho vazio também passa por `finish_tenant_tx` com `Ok(SearchResponse { results: vec![], .. })`, garantindo `reassert` + `commit` e rollback em erro.
- **Risco**: regressão silenciosa de isolamento por teste vácuo. **Mitigação**: mutação com policy permissiva no DB descartável deve fazer o cenário cross-org falhar (SC-004); drenagem do pool após commit detecta GUC residual.
- **Risco**: drift de floors ou contagem de testes ao estender o contrato. **Mitigação**: nenhuma função de teste `db_` nova; piso `search` = 8 e total 92 em lockstep `FLOORS`↔`run_leg`.
- **Risco**: acoplamento residual ao `db_pool` (imports/`AppState`) após a mudança de assinatura. **Mitigação**: `search_pg` deixa de receber `&AppState`; imports não usados são removidos, sob `-D warnings`.

## Assumptions

- PostgreSQL 18 descartável em porta livre, com as migrations de `flora-core/src/migrations/sql/` aplicadas e sem dado de produção; `FLORA_DATABASE__POSTGRES_URL` e `DATABASE_URL` apontam para o mesmo DB (sem registrar valores secretos).
- O wrapper de 127 e a guarda `find_by_user_and_organization_in_tx` de 128 já existem e estão verificados; este ciclo apenas os reaproveita no slice `search` (Fase 0f).
- O filtro `WHERE organization_id = $1` da aplicação continua sendo a fronteira primária de isolamento; o wrapper é inofensivo sem policies e não autoriza promoção de RLS (ADR-0006 §2).
- Reaproveitam-se `AppState::db_pool`, `flora_core::error::{Error, Result}`, SQLx, `Uuid` e `chrono` já presentes; nenhuma dependência nova.
- O Meilisearch permanece dormente e não autoritativo: `state.search_service` continua ignorado pelo caminho PG, mesmo quando configurado (contrato `db_search_pg_authoritative_with_meilisearch_configured` preservado).
- Os oito contratos ignorados do leg `search` são preservados como funções; a prova GUC e a ausência de vazamento são acrescentadas como helper chamado no corpo existente, sem elevar o piso do leg.
- `users`/`organizations` permanecem fora do escopo RLS (ADR-0005); a extração de sessão ocorre antes de `begin_tenant`.
- SemVer, changelog e procedimento de rollback deste incremento são registrados no artefato de release do ciclo, não neste spec.
- Resultados não observados permanecem `PENDENTE`/`[NV]` no roteiro/evidência; este documento define critérios, não registra execução.

## Referências

- `docs/adr/0003-autonomous-merge-under-deterministic-gates.md`
- `docs/adr/0005-rls-multi-tenant-fail-closed.md`
- `docs/adr/0006-rollout-rls-sem-required-check-condicional.md`
- `specs/127-rls-tenant-tx/spec.md`, `specs/128-rls-tenant-guards/spec.md`, `specs/129-rls-notifications/spec.md`, `specs/131-rls-channels/spec.md`, `specs/132-rls-workspaces/spec.md`
- `flora-core/src/rls.rs`
- `flora-api/src/routes/search.rs`, `flora-api/src/routes/channels.rs` (padrão `begin_tenant`/`reassert`/`finish_tenant_tx`)
- `flora-tests/src/contract/search.rs`, `flora-tests/src/contract/messaging.rs` (padrão de drenagem de GUC pós-commit)
- `scripts/ci/check_gate_integrity.py`, `.github/workflows/rust.yml`
