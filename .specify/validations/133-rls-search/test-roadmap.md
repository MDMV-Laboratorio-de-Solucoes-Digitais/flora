# Roteiro de testes — ciclo 133 search na transação tenant (RLS Fase 0f)

**Slug**: `133-rls-search` · **Data**: 2026-12-01 · **Base**: `dbf5f758c2` · **Branch**: `feature/133-rls-search` · **Worktree**: `.specify/queue/worktrees/rls-search-20261201`

## Escopo / consumidor

Migrar o **handler de busca** (`GET /api/v1/search`) para a transação tenant — etapa (a) da Fase 0f do ADR-0006, reaproveitando o wrapper `TenantTx` (127) e a guarda `find_by_user_and_organization_in_tx` (128), pré-condição para qualquer promoção de RLS (ADR-0005/0006; canário 067). Consumidor: **membro autenticado que busca mensagens, tarefas e arquivos da organização da sessão verificada**, através de `AuthExtractor::require_org()` → `begin_tenant()` → `find_by_user_and_organization_in_tx()` → `search_pg(tenant.executor(), ...)` → `SearchResponse`.

Rota alcançada: `GET /api/v1/search`. Contrato do GUC (ADR-0005 §Decisão 2): derivar **apenas** de `require_org()`; `BEGIN` explícito; `SELECT set_config('app.current_organization_id', $org::text, true)` como **primeira instrução**; reafirmar antes do `COMMIT`; nunca `SET` nem `set_config(..., false)`. O filtro da app (`WHERE organization_id = $1` nas três consultas FTS) continua sendo a fronteira primária; o wrapper é inofensivo sem policies. Comportamento preservado: query vazia ⇒ `200` com `results: []`; `limit` default 20 / cap 50; normalização de `type`; `source: "postgres"` e Meilisearch dormente/não autoritativo. Fora de escopo: policies/`FORCE` em runtime, required checks, proteção de branch, credenciais, migrations, deploy, frontend.

## Pré-condições

- Worktree isolada `.specify/queue/worktrees/rls-search-20261201`, branch `feature/133-rls-search`, base `dbf5f758c2`. Apenas os paths do ciclo são tocados: `flora-api/src/routes/search.rs`, `flora-tests/src/contract/search.rs`, `specs/133-rls-search/spec.md`, `.specify/validations/133-rls-search/test-roadmap.md` e, se aplicável, a nota append-only em `.specify/memory/STATE.md` (convenção dos ciclos 128–132). O checkout principal e as demais worktrees permanecem intocados; `PROGRESSO.md`, o ledger, `Cargo.toml`/`Cargo.lock`, workflows e migrations não são editados.
- **PostgreSQL 18 descartável em porta livre**, distinto do baseline e das provas anteriores, database descartável com as migrations de `flora-core/src/migrations/sql/` aplicadas e **sem dado de produção**. Exportar `FLORA_DATABASE__POSTGRES_URL` e `DATABASE_URL` com o mesmo valor; tirar snapshot antes de qualquer prova. Papéis usados na prova sem `BYPASSRLS`. Nenhum valor secreto é registrado nos blocos de captura.
- **Gate do ALVO**: `python3 scripts/ci/check_gate_integrity.py` — **11 legs / 92 pisos**, em lockstep entre `FLOORS` e `run_leg` de `.github/workflows/rust.yml`: auth 25, messaging 5, websocket 9, **search 8**, notifications 6, files 8, tasks 7, workspace 3, rbac 5, bootstrap 13, hitl 3. O filtro do leg `search` é `contract::search::db_` (o módulo interno `db_search` faz parte do path, e o prefixo casa por substring). Nenhum leg é inventado e nenhum required check é condicionado por flag (ADR-0003/0006).
- Convenção Rust: `flora_core::error::{Error, Result}` / `Error::from_sqlx`, `///` em itens públicos e `deny` para `unsafe_code`, `missing_docs`, `missing_debug_implementations`, `unreachable_pub`, `unused_results`, `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `allow_attributes`, `unused_qualifications`, `explicit_auto_deref`, `needless_borrow`, `redundant_closure`. Sem dependência externa nova e sem `#[allow]`.
- O agente redator é **edit-only**: não executa gates, fmt, clippy, testes, build, `git add/commit/push` nem comandos remotos. Todo resultado permanece `PENDENTE`/`[NV]` até execução pelo orquestrador; nenhum bloco abaixo registra evidência observada.

## Passos

1. **Estrutura da migração (code structure)** — **Ação**: em `flora-api/src/routes/search.rs`, abrir uma única `flora_core::rls::begin_tenant(&state.db_pool, org_id)` no handler `search`, com `org_id` somente de `AuthExtractor::require_org()` (mesmo `map_err` para `Error::Validation { field: "organization_id" }`). Trocar `PgMembershipRepository::find_by_user_and_organization(...)` por `find_by_user_and_organization_in_tx(tenant.executor(), auth.user_id, org_id)`, preservando `Error::Forbidden("Not a member")`. Trocar a assinatura de `search_pg` de `(&AppState, ...)` para `(&mut PgConnection, org_id, query, types, limit)`, chamando-a com `tenant.executor()` e mantendo as três consultas FTS (messages, tasks, files), bindings, `ORDER BY`, `LIMIT`, merge sort e `truncate` inalterados. Finalizar todo caminho (inclusive query vazia) por um helper local `finish_tenant_tx` copiado de `flora-api/src/routes/channels.rs` (`reassert()` antes de `commit()`; rollback preservando o erro original). Não alterar `SearchQuery`/`SearchResult`/`SearchResponse`, `create_search_router`, rota, status, `source` ou normalização de `type`/`limit`. **Resultado esperado**: 1 `begin_tenant` por request; 0 `set_config` fora do wrapper; 0 consulta FTS no `db_pool`; `search_pg` com `&mut PgConnection`; nenhuma transação deixada aberta em erro; DTOs/rota inalterados. **Automatizável?**: parcialmente (inspeção + `git diff`; o comportamento é coberto pelos passos 3–4). **Superfície**: `flora-api/src/routes/search.rs`. **Captura**: Bloco A.

2. **Formatação e lints** — **Ação**: na raiz da worktree, `cargo fmt --all -- --check` e `cargo clippy --workspace --all-targets -- -D warnings`. **Resultado esperado**: RC 0 em ambos; zero violações dos lints `deny` listados nas pré-condições, sem `#[allow]` novo e sem dependência externa nova (nenhuma linha nova em `Cargo.lock` por crate externo). **Automatizável?**: sim. **Superfície**: workspace Rust inteiro. **Captura**: Bloco B.

3. **Contratos DB do leg `search`** — **Ação**: com PG18 descartável em porta livre, exportar `FLORA_DATABASE__POSTGRES_URL`/`DATABASE_URL` e rodar `cargo test -p flora-tests 'contract::search::db_' -- --ignored --test-threads=1`, cobrindo os oito contratos existentes: `db_search_pg_fallback_returns_matching_message`, `db_search_empty_query_and_type_filter_behavior`, `db_search_tenant_isolation_and_deleted_excluded`, `db_search_pg_fallback_returns_tasks_and_files`, `db_search_pg_fallback_tasks_files_tenant_and_deleted_isolation`, `db_search_pg_fallback_type_normalization_and_limit_bounds`, `db_search_pg_authoritative_with_meilisearch_configured` e `db_search_pg_matches_hyphenated_names`. O contrato `db_search_tenant_isolation_and_deleted_excluded` é estendido no próprio corpo por um helper (não um teste) chamado `assert_tenant_guc_bound_and_not_leaked(&state, seed_a.org.id)` — binding da GUC, `reassert()` e ausência de vazamento pós-commit; o teste passa `state.clone()` para `search_app` para manter o `state` disponível ao helper. **Resultado esperado**: `test result: ok`, **8 passed / 0 failed**; nenhuma função de teste `db_` nova; nenhuma asserção existente removida ou afrouxada; query vazia `200` com `results: []`; cross-org sem resultado; `is_deleted` excluído; `type`/`limit` inalterados. **Automatizável?**: sim. **Superfície**: `flora-tests/src/contract/search.rs` + PG18 descartável. **Captura**: Bloco C.

4. **Cenário GUC ativo / ausente / cross-org / vazamento (prova descartável)** — **Ação**: na mesma instância PG18 descartável, com papéis sem `BYPASSRLS`, executar a prova com `set_config('app.current_organization_id', <uuid>, true)` sobre `messages`, `tasks` e `files`: (i) GUC da org A ativo → dados da org A visíveis, `current_setting('app.current_organization_id', true)` igual ao UUID de A, inclusive após `reassert()`; (ii) GUC ausente/vazio → zero linhas (fail-closed, sem fallback permissivo); (iii) GUC da org B consultando dados da org A → zero linhas; (iv) mutation test com policy permissiva `USING (true)` apenas no DB descartável → a asserção cross-org DEVE falhar, provando que o teste não é vácuo; restaurar a policy e aplicar `NO FORCE` + `DISABLE ROW LEVEL SECURITY` + `DROP POLICY`; (v) após `COMMIT`/`ROLLBACK`, drenar as conexões ociosas do pool com `try_acquire` (após `yield` 5×, mantendo-as em um vetor) e verificar `current_setting(..., true)` vazio/`NULL` em cada uma, sem vazamento entre requests. **Resultado esperado**: (i) UUID de A; (ii) 0; (iii) 0; (iv) asserção falha sob policy permissiva e volta a 0 após restauração; (v) 0 conexões com resíduo. **Automatizável?**: sim (parcialmente manual na mutação). **Superfície**: DB descartável + helper do contrato. **Captura**: Bloco D.

5. **Gate determinístico** — **Ação**: `python3 scripts/ci/check_gate_integrity.py` (com `TMPDIR` gravável) na raiz da worktree. **Resultado esperado**: `gate-integrity: PASS`, `GATE_RC=0`, **11 legs / 92 pisos** e piso `search` = 8, filtro `contract::search::db_` em lockstep com `FLOORS`; nenhum outro piso alterado e nenhum `skipped` em required check (ADR-0003/0006). **Automatizável?**: sim. **Superfície**: `scripts/ci/check_gate_integrity.py`, `.github/workflows/rust.yml`. **Captura**: Bloco E.

6. **Higiene de diff** — **Ação**: `git diff --check` e `git status --short` na worktree. **Resultado esperado**: RC 0, sem erros de whitespace, e apenas os paths do ciclo alterados: `flora-api/src/routes/search.rs`, `flora-tests/src/contract/search.rs`, `specs/133-rls-search/spec.md`, `.specify/validations/133-rls-search/test-roadmap.md` e, se aplicável, a nota append-only em `.specify/memory/STATE.md`; nenhuma mudança em migrations, policies, workflows, credenciais, `Cargo.toml`/`Cargo.lock` ou frontend; `PROGRESSO.md` e o ledger intocados. **Automatizável?**: sim. **Superfície**: worktree isolada inteira (inspeção). **Captura**: Bloco F.

## Capturas (preenchidas apenas após execução)

> Todos os blocos abaixo estão `PENDENTE`/`[NV]`. O orquestrador cola a saída literal; nenhum valor é inventado.

### Bloco A — Estrutura da migração

```
Status: PENDENTE [NV]
Comando(s): inspeção de flora-api/src/routes/search.rs e git diff
Saída: [NV] (esperado: 1 begin_tenant por request; 0 set_config fora do wrapper; 0 consulta FTS no db_pool; search_pg com &mut PgConnection; finish_tenant_tx local; DTOs/rota inalterados)
```

### Bloco B — fmt / clippy

```
Status: PENDENTE [NV]
Comando: cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings
RC: [NV]
Saída: [NV]
```

### Bloco C — contratos search

```
Status: PENDENTE [NV]
Comando: cargo test -p flora-tests 'contract::search::db_' -- --ignored --test-threads=1
Resultado: [NV] (esperado: 8 passed / 0 failed)
Query vazia: [NV] (esperado: 200, results == [])
Cross-org: [NV] (esperado: nenhum resultado de outra org)
GUC/reassert/leak (assert_tenant_guc_bound_and_not_leaked): [NV] (esperado: bound == UUID de A; reasserted == UUID de A; 0 resíduo pós-commit)
```

### Bloco D — prova GUC / fail-closed / cross-org / vazamento

```
Status: PENDENTE [NV]
(i) GUC org A ativo: [NV] (esperado: UUID de A; linhas de A visíveis)
(ii) GUC ausente/vazio: [NV] (esperado 0)
(iii) GUC org B x dados org A: [NV] (esperado 0)
(iv) mutation policy USING(true) -> asserção falha: [NV]
Baseline restaurado (NO FORCE + DISABLE + DROP POLICY): [NV]
(v) Persistência pós COMMIT/ROLLBACK (drenagem try_acquire): [NV] (esperado 0)
```

### Bloco E — gate integrity

```
Status: PENDENTE [NV]
Comando: python3 scripts/ci/check_gate_integrity.py
GATE_RC: [NV] (esperado 0)
Saída: [NV] (esperado gate-integrity: PASS, 11 legs / 92 pisos, search=8)
```

### Bloco F — higiene

```
Status: PENDENTE [NV]
Comando: git diff --check && git status --short
RC: [NV]
Paths alterados: [NV] (esperado: os 4 paths do ciclo + eventual nota append-only em STATE.md)
```

## Rollback

1. Reverter a migração do slice por commit reverso explícito (`git revert <sha>`), sem `git push --force` nem `--force-with-lease` (**NO FORCE**).
2. Se uma prova tiver aplicado policies no DB descartável: `ALTER TABLE messages NO FORCE ROW LEVEL SECURITY;` (idem `tasks`/`files` se aplicável) e depois `DISABLE ROW LEVEL SECURITY` seguido de `DROP POLICY flora_tenant_isolation ON messages;` — nunca em runtime/produção (ADR-0006 §4); `NO FORCE` sozinho não desliga RLS.
3. **Manter** o filtro `WHERE organization_id = $1` nas três consultas FTS e a checagem de membership original: nunca saíram e continuam sendo a fronteira de isolamento primária (ADR-0005). O caminho `search_pg` com `&mut PgConnection` pode voltar a `&AppState`/`db_pool` sem alterar SQL; DTOs e rota não foram tocados.
4. Nenhuma `DELETE`, `UPDATE`, `TRUNCATE`, migration reversa, troca de credencial, mudança de required check ou deploy faz parte do rollback. Snapshot do DB descartável é evidência, não é restaurado cegamente.
5. Reexecutar os passos 2–5 após o rollback e anexar as saídas ao artefato de evidência do ciclo, mantendo `PENDENTE`/`[NV]` para o que não for reexecutado.
