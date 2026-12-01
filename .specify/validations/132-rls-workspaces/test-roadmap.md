# Roteiro de testes — ciclo 132 workspaces na transação tenant (RLS Fase 0e)

**Slug**: `132-rls-workspaces` · **Data**: 2026-11-30 · **Base**: `1cbcf065f8` · **Branch**: `feature/132-rls-workspaces` · **Worktree**: `.specify/queue/worktrees/rls-workspaces-20261201`

## Escopo / consumidor

Migrar o **slice de workspaces** para a transação tenant — etapa (a) da Fase 0e do ADR-0006, reaproveitando o wrapper `TenantTx` (127) e as guardas `*_in_tx` (128/129), pré-condição para qualquer promoção de RLS (ADR-0005/0006; canário 067). Consumidor: **membro autenticado que lista, cria, lê, atualiza, apaga e troca workspaces da organização da sessão verificada**, através de `AuthExtractor::require_org()` → `find_by_user_and_organization_in_tx()` → `begin_tenant()` → variantes `*_in_tx` → `WorkspaceResponse`/`WorkspaceSwitchResponse`.

Rotas alcançadas: `GET /api/v1/workspaces`, `POST /api/v1/workspaces`, `GET /api/v1/workspaces/{workspace_id}`, `PATCH /api/v1/workspaces/{workspace_id}`, `DELETE /api/v1/workspaces/{workspace_id}`, `POST /api/v1/workspaces/{workspace_id}/switch`. Contrato do GUC (ADR-0005 §Decisão 2): derivar **apenas** de `require_org()`; `BEGIN` explícito; `SELECT set_config('app.current_organization_id', $org::text, true)` como **primeira instrução**; reafirmar antes do `COMMIT`; nunca `SET` nem `set_config(..., false)`. O filtro da app continua sendo a fronteira primária; o wrapper é inofensivo sem policies. Fora de escopo: policies/`FORCE` em runtime, required checks, proteção de branch, credenciais, migrations, deploy, frontend.

## Pré-condições

- Worktree isolada `.specify/queue/worktrees/rls-workspaces-20261201`, branch `feature/132-rls-workspaces`, base `1cbcf065f8`. Apenas os paths do ciclo são tocados: `flora-api/src/routes/workspace.rs`, `flora-api/Cargo.toml` (linha `validator.workspace = true`), `flora-core/src/repositories/workspace_repository.rs`, `flora-core/src/repositories/role_repository.rs`, `flora-tests/src/contract/workspace.rs`, `specs/132-rls-workspaces/spec.md`, `.specify/validations/132-rls-workspaces/**`, `.specify/releases/132-rls-workspaces/release.md` e a nota append-only em `STATE.md`. O checkout principal e as demais worktrees permanecem intocados; `PROGRESSO.md` e o ledger não são editados; `Cargo.lock` recebe apenas a aresta `validator` de `flora-api` (crate já existente, sem novo pacote externo).
- **PostgreSQL 18 descartável em porta livre**, distinto do baseline e das provas anteriores, database descartável com as migrations de `flora-core/src/migrations/sql/` aplicadas e **sem dado de produção**. Exportar `FLORA_DATABASE__POSTGRES_URL` e `DATABASE_URL` com o mesmo valor; tirar snapshot antes de qualquer prova. Papéis usados na prova sem `BYPASSRLS`. Nenhum valor secreto é registrado nos blocos de captura.
- **Gate do ALVO**: `python3 scripts/ci/check_gate_integrity.py` — **11 legs / 92 pisos**, em lockstep entre `FLOORS` e `run_leg` de `.github/workflows/rust.yml`: auth 25, messaging 5, websocket 9, search 8, notifications 6, files 8, tasks 7, **workspace 3**, rbac 5, bootstrap 13, hitl 3. O filtro do leg `workspace` é `contract::workspace::db::db_` (o módulo interno `db` faz parte do path). Nenhum leg é inventado e nenhum required check é condicionado por flag (ADR-0003/0006).
- Convenção Rust: `flora_core::error::{Error, Result}` / `Error::from_sqlx`, `///` em itens públicos e `deny` para `unsafe_code`, `missing_docs`, `missing_debug_implementations`, `unreachable_pub`, `unused_results`, `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `allow_attributes`, `unused_qualifications`, `explicit_auto_deref`, `needless_borrow`, `redundant_closure`. `validator` já é dependência de workspace; a única mudança de dependência admitida é torná-la direta em `flora-api`, sem nova dependência externa.
- O agente redator é **edit-only**: não executa gates, fmt, clippy, testes, build, `git add/commit/push` nem comandos remotos. Todo resultado permanece `PENDENTE`/`[NV]` até execução pelo orquestrador; nenhum bloco abaixo registra evidência observada.

## Passos

1. **Estrutura da migração (code structure)** — **Ação**: migrar os seis handlers de `flora-api/src/routes/workspace.rs` (`list_workspaces`, `create_workspace`, `get_workspace`, `update_workspace`, `delete_workspace`, `switch_workspace`) para `flora_core::rls::begin_tenant(&state.db_pool, org_id)`, com `org_id` somente de `flora-api/src/extractors/auth.rs::require_org()` (mesmo `map_err` para `Error::Validation { field: "organization_id" }`). Mover a verificação de membro para `PgMembershipRepository::find_by_user_and_organization_in_tx(tenant.executor(), user_id, org_id)` preservando `Error::Forbidden("Not a member")`; mover o lookup de role para o novo `PgRoleRepository::find_by_id_and_organization_in_tx` preservando `Error::RoleNotFound(membership.role_id.to_string())`; executar leitura/escrita por variantes `*_in_tx` inerentes — `PgWorkspaceRepository::{find_by_organization_id_in_tx, create_in_tx, update_in_tx, delete_in_tx}` mais o `find_by_id_in_tx` já existente — sem alterar as traits de `flora-core/src/traits/repository.rs`. Preservar a ordem de checagens por handler e os status (403 cross-org, 404 `WorkspaceNotFound`, 403 "Insufficient permissions", `201`/`204`/`200`). Copiar para `workspace.rs` o helper local `finish_tenant_tx` de `channels.rs` (reassert antes do commit; rollback preservando o erro original; `Error::from_sqlx`). Adicionar `validator.workspace = true` em `flora-api/Cargo.toml`, importar `validator::Validate` e validar `CreateWorkspaceInput`/`UpdateWorkspaceInput` na mesma posição relativa em que o `WorkspaceService` validava; construir com `Workspace::new(org_id, ...)` e aplicar o merge de update (`unwrap_or`/`or`, `updated_at = Utc::now()`). Não alterar DTOs, `create_workspace_router`, `WorkspaceService`, `AppState`, policies, migrations ou workflows. **Resultado esperado**: exatamente uma chamada `begin_tenant` por handler; nenhum `set_config` fora do wrapper; nenhuma consulta de workspace/membership/role no `db_pool` dentro dos seis handlers; `WorkspaceService` intocado; nenhuma mudança de rota/status/DTO. **Automatizável?**: parcial (inspeção/`git diff`); a compilação do passo 2 confirma o restante. **Superfície**: `flora-api/src/routes/workspace.rs`, `flora-api/Cargo.toml`, dois repositórios de `flora-core`. **Captura**: Bloco A.

2. **Formatação e lints** — **Ação**: na raiz da worktree, `cargo fmt --all -- --check` e `cargo clippy --workspace --all-targets -- -D warnings`. **Resultado esperado**: RC 0 em ambos; zero violações dos lints `deny` listados nas pré-condições, sem `#[allow]` novo e sem dependência externa nova (nenhuma linha nova em `Cargo.lock` por crate externo). **Automatizável?**: sim. **Superfície**: workspace Rust inteiro. **Captura**: Bloco B.

3. **Contratos DB do leg `workspace`** — **Ação**: com PG18 descartável em porta livre, exportar `FLORA_DATABASE__POSTGRES_URL`/`DATABASE_URL` e rodar `cargo test -p flora-tests 'contract::workspace::db::db_' -- --ignored --test-threads=1`, cobrindo os três contratos existentes: `db_workspace_list_returns_seeded_workspace`, `db_n3_cross_org_role_lookup_rejected` e `db_workspace_isolation_between_orgs` (este último estendido no próprio corpo com binding de GUC, `reassert()`, ausência de vazamento pós-commit e cross-org `GET`/`PATCH`/`DELETE`). **Resultado esperado**: `test result: ok`, **3 passed / 0 failed**; nenhuma função `db_` nova; nenhuma asserção existente removida ou afrouxada; cross-org de leitura e mutação 403 e o workspace da outra org permanece existente/inalterado; nenhuma linha cross-org retornada. **Automatizável?**: sim. **Superfície**: `flora-tests/src/contract/workspace.rs`, `flora-api/src/routes/workspace.rs`, repositórios do slice. **Captura**: Bloco C.

4. **Cenário GUC ativo / ausente / cross-org / vazamento (prova descartável)** — **Ação**: na mesma instância PG18 descartável, com papéis sem `BYPASSRLS`, executar a prova com `set_config('app.current_organization_id', <uuid>, true)` sobre `workspaces` (e `roles`/`memberships` para as guardas): (i) GUC da org A ativo → workspace da org A visível, `current_setting(..., true)` igual ao UUID de A; (ii) GUC ausente/vazio → zero linhas (fail-closed, sem fallback permissivo); (iii) GUC da org B consultando workspace da org A → zero linhas; (iv) mutation test com policy permissiva `USING (true)` apenas no DB descartável → a asserção cross-org DEVE falhar, provando que o teste não é vácuo; restaurar a policy e aplicar `NO FORCE` + `DISABLE ROW LEVEL SECURITY` + `DROP POLICY`, confirmando o baseline; (v) após `COMMIT`/`ROLLBACK` do wrapper, drenar as conexões ociosas do pool com `try_acquire` (após `yield` 5×, mantendo-as até a checagem) e confirmar `current_setting(..., true)` vazio/`NULL` em cada uma. Adicionalmente, exercitar `GET`/`PATCH`/`DELETE` cross-org via router com a sessão da org A contra workspace da org B: os três 403, e a sessão da org B continua enxergando o recurso. **Resultado esperado**: (i) >0; (ii) 0; (iii) 0; (iv) asserção falha sob policy permissiva e volta a 0 após restauração; (v) 0 residual em todas as conexões drenadas; mutações cross-org 403 e sem efeito. **Automatizável?**: sim (SQL manual/psql na instância descartável). **Superfície**: DB descartável + `flora-core/src/rls.rs`. **Captura**: Bloco D.

5. **Gate determinístico** — **Ação**: `python3 scripts/ci/check_gate_integrity.py` (com `TMPDIR` gravável) na raiz da worktree. **Resultado esperado**: `gate-integrity: PASS`, `GATE_RC=0`, **11 legs / 92 pisos** e piso `workspace` = 3, filtro `contract::workspace::db::db_` em lockstep com `FLOORS`; nenhum outro piso alterado e nenhum `skipped` em required check (ADR-0003/0006). **Automatizável?**: sim. **Superfície**: `scripts/ci/check_gate_integrity.py`, `.github/workflows/rust.yml`. **Captura**: Bloco E.

6. **Higiene de diff** — **Ação**: `git diff --check` e `git status --short` na worktree. **Resultado esperado**: RC 0, sem erros de whitespace, e apenas os paths do ciclo alterados: `flora-api/src/routes/workspace.rs`, `flora-api/Cargo.toml`, `flora-core/src/repositories/workspace_repository.rs`, `flora-core/src/repositories/role_repository.rs`, `flora-tests/src/contract/workspace.rs`, `specs/132-rls-workspaces/spec.md`, `.specify/validations/132-rls-workspaces/test-roadmap.md`; nenhuma mudança em migrations, policies, workflows, credenciais ou frontend; `STATE.md` apenas com nota append-only; `Cargo.lock` apenas com a aresta `validator`; `PROGRESSO.md` e o ledger intocados. **Automatizável?**: sim. **Superfície**: worktree isolada inteira (inspeção). **Captura**: Bloco F.

## Capturas (preenchidas apenas após execução)

> Todos os blocos abaixo estão `PENDENTE`/`[NV]`. O orquestrador cola a saída literal; nenhum valor é inventado.

### Bloco A — Estrutura da migração

```
Status: PENDENTE [NV]
Comando(s): inspeção de flora-api/src/routes/workspace.rs, dos repositórios e git diff
Saída: [NV] (esperado: 1 begin_tenant por handler; 0 set_config fora do wrapper; 0 consulta de workspace/membership/role no db_pool nos handlers; DTOs/rotas inalterados)
```

### Bloco B — fmt / clippy

```
Status: PENDENTE [NV]
Comando: cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings
RC: [NV]
Saída: [NV]
```

### Bloco C — contratos workspace

```
Status: PENDENTE [NV]
Comando: cargo test -p flora-tests 'contract::workspace::db::db_' -- --ignored --test-threads=1
Resultado: [NV] (esperado: 3 passed / 0 failed)
Cross-org GET/PATCH/DELETE: [NV] (esperado: 403/403/403; recurso da org B intacto)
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
Saída: [NV] (esperado gate-integrity: PASS, 11 legs / 92 pisos, workspace=3)
```

### Bloco F — higiene

```
Status: PENDENTE [NV]
Comando: git diff --check && git status --short
RC: [NV]
Paths alterados: [NV] (esperado: apenas os 7 paths do ciclo)
```

## Rollback

1. Reverter a migração do slice por commit reverso explícito (`git revert <sha>`), sem `git push --force` nem `--force-with-lease` (**NO FORCE**).
2. Se uma prova tiver aplicado policies no DB descartável: `ALTER TABLE workspaces NO FORCE ROW LEVEL SECURITY;` (e `roles`/`memberships` se aplicável) e depois `DISABLE ROW LEVEL SECURITY` seguido de `DROP POLICY flora_tenant_isolation ON workspaces;` — nunca em runtime/produção (ADR-0006 §4); `NO FORCE` sozinho não desliga RLS.
3. **Manter** os filtros `WHERE organization_id = ?` / comparações `organization_id != org_id` da aplicação e as checagens de membership/role originais: nunca saíram e continuam sendo a fronteira de isolamento primária (ADR-0005). `WorkspaceService` e as traits não foram alterados e seguem disponíveis.
4. Nenhuma `DELETE`, `UPDATE`, `TRUNCATE`, migration reversa, troca de credencial, mudança de required check ou deploy faz parte do rollback. Snapshot do DB descartável é evidência, não é restaurado cegamente.
5. Reexecutar os passos 2–5 após o rollback e anexar as saídas ao artefato de evidência do ciclo, mantendo `PENDENTE`/`[NV]` para o que não for reexecutado.
