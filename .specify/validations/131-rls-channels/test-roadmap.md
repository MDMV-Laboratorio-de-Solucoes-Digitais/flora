# Roteiro de testes — ciclo 131 canais e mensagens na transação tenant (RLS Fase 0d)

**Slug**: `131-rls-channels` · **Data**: 2026-11-30 · **Base**: `github/dev@3a0c5312f6` · **Branch**: `feature/131-rls-channels` · **Worktree**: `.specify/queue/worktrees/rls-channels-20261130`

## Escopo / consumidor

Migrar o **slice de canais e mensagens** para a transação tenant — etapa (a) da Fase 0d do ADR-0006, reaproveitando o wrapper `TenantTx` (127) e as guardas `*_in_tx` (128/129), pré-condição para qualquer promoção de RLS (ADR-0005/0006; canário 067). Consumidor: **membro autenticado que lista canais, lista/publica mensagens, edita e apaga as próprias mensagens da organização da sessão verificada**, através de `AuthExtractor::require_org()` → `ensure_user_in_org_in_tx()` → `begin_tenant()` → variantes `*_in_tx` → `ChannelResponse`/`MessageResponse`.

Rotas alcançadas: `GET /api/v1/channels` (`workspace_id`), `POST /api/v1/channels`, `GET /api/v1/channels/{channel_id}/messages` (`limit`/`after`/`before`), `POST /api/v1/channels/{channel_id}/messages`, `PATCH /api/v1/channels/{channel_id}/messages/{msg_id}`, `DELETE /api/v1/channels/{channel_id}/messages/{msg_id}`. Contrato do GUC (ADR-0005 §Decisão 2): derivar **apenas** de `require_org()`; `BEGIN` explícito; `SELECT set_config('app.current_organization_id', $org::text, true)` como **primeira instrução**; reafirmar antes do `COMMIT`; nunca `SET` nem `set_config(..., false)`. O filtro da app continua sendo a fronteira primária; o wrapper é inofensivo sem policies. Fora de escopo: policies/`FORCE` em runtime, required checks, proteção de branch, credenciais, deploy, produção, migrations, mudança de DTO e frontend.

## Pré-condições

- Worktree isolada `.specify/queue/worktrees/rls-channels-20261130`, branch `feature/131-rls-channels`, base `github/dev@3a0c5312f6`. Nenhum path fora do ciclo é tocado (dois artefatos de validação mais código/contratos do slice). O checkout principal e as demais worktrees permanecem intocados.
- **PostgreSQL 18 descartável em porta livre**, distinto do baseline e das provas anteriores, database descartável com as migrations de `flora-core/src/migrations/sql/` aplicadas e **sem dado de produção**. Exportar `FLORA_DATABASE__POSTGRES_URL` e `DATABASE_URL` com o mesmo valor; tirar snapshot antes de qualquer prova. Nenhum valor secreto é registrado nos blocos de captura.
- **Gate do ALVO**: `python3 scripts/ci/check_gate_integrity.py` — **11 legs / 92 pisos**, em lockstep entre `FLOORS` e `run_leg` de `.github/workflows/rust.yml`: auth 25, **messaging 5**, websocket 9, search 8, notifications 6, files 8, tasks 7, workspace 3, rbac 5, bootstrap 13, hitl 3. Nenhum leg é inventado e nenhum required check é condicionado por flag (ADR-0003/0006).
- Convenção Rust: `flora_core::error::{Error, Result}` / `Error::from_sqlx`, `#[must_use]` em APIs puras, `///` em itens públicos e `deny` para `unsafe_code`, `missing_docs`, `missing_debug_implementations`, `unreachable_pub`, `unused_results`, `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `allow_attributes`, `unused_qualifications`, `explicit_auto_deref`, `needless_borrow`, `redundant_closure`. Sem dependências novas.
- O agente redator é **edit-only**: não executa gates, fmt, clippy, testes, build, `git add/commit/push` nem comandos remotos. Todo resultado permanece `PENDENTE`/`[NV]` até execução pelo orquestrador; nenhum bloco abaixo registra evidência observada.

## Passos

1. **Estrutura da migração (code structure)** — **Ação**: migrar os seis handlers de `flora-api/src/routes/channels.rs` (`list_channels`, `create_channel`, `list_messages`, `post_message`, `edit_message`, `delete_message`) para `flora_core::rls::begin_tenant(&state.db_pool, org_id)`, com `org_id` somente de `flora-api/src/extractors/auth.rs::require_org()`; mover a verificação de membro de `list_channels`/`create_channel` para `PgMembershipRepository::find_by_user_and_organization_in_tx` no executor da transação, preservando `Error::Forbidden("Not a member")` (a guarda compartilhada `ensure_user_in_org_in_tx` tem semântica de `assignee_id` e não é usada aqui); executar leitura/escrita por variantes `*_in_tx` inerentes — `PgChannelRepository::{find_by_id_in_tx, find_by_workspace_id_in_tx, create_in_tx}`, `PgMessageRepository::{find_by_id_in_tx, find_by_channel_id_in_tx, find_by_channel_id_after_in_tx, create_in_tx, update_in_tx, soft_delete_in_tx}`, `PgNotificationRepository::create_in_tx` — todas no mesmo `&mut PgConnection`; chamar `reassert()` antes de `commit()` e `rollback()` em erro. A notificação de resposta de `post_message` deve rodar em transação tenant própria **após** o commit da mensagem, com `tracing::warn` em falha (sem alterar o `201`). Enriquecimento de autores (`users`) após o commit; traits de `flora-core/src/traits/repository.rs` intocadas. **Resultado esperado**: cada handler tem exatamente um `begin_tenant`; nenhum `set_config` fora de `flora-core/src/rls.rs`; nenhuma consulta de canal/mensagem/associação no `db_pool` dentro dos handlers; `PgWorkspaceRepository`/`PgUserRepository` preservam o comportamento atual fora do escopo RLS; DTOs e status inalterados. **Automatizável?**: parcial (inspeção de código + `grep`/`git diff`; revisão humana do fluxo). **Superfície**: `flora-api/src/routes/channels.rs`, `flora-core/src/repositories/{channel_repository,message_repository,notification_repository}.rs`. **Captura**: Bloco A.

2. **Formatação e lints** — **Ação**: na raiz da worktree, `cargo fmt --all -- --check` e `cargo clippy --workspace --all-targets -- -D warnings`. **Resultado esperado**: RC 0 em ambos; zero violações dos lints `deny` listados nas pré-condições, sem `#[allow]` novo e sem dependências novas. **Automatizável?**: sim. **Superfície**: workspace Rust inteiro. **Captura**: Bloco B.

3. **Contratos DB do leg `messaging`** — **Ação**: com PG18 descartável em porta livre, exportar `FLORA_DATABASE__POSTGRES_URL`/`DATABASE_URL` e rodar `cargo test -p flora-tests 'contract::messaging::db_' -- --ignored --test-threads=1`, cobrindo os cinco contratos existentes: `db_channel_and_message_rest_slice`, `db_message_path_mismatch_rejected`, `db_cross_org_channel_access_forbidden`, `db_message_catch_up_after_cursor`, `db_messages_include_author_display_name_across_post_list_and_catchup`. **Resultado esperado**: `test result: ok`, **5 passed / 0 failed**, sem elevar o piso do leg e nenhuma linha cross-org; nenhuma asserção existente editada. **Automatizável?**: sim. **Superfície**: `flora-tests/src/contract/messaging.rs`, `flora-api/src/routes/channels.rs`, repositórios `*_in_tx`. **Captura**: Bloco C.

4. **Cenário GUC ativo / ausente / cross-org (prova descartável)** — **Ação**: na mesma instância PG18 descartável, com papéis sem `BYPASSRLS`, executar a prova com `set_config('app.current_organization_id', <uuid>, true)` sobre `channels` e `messages`: (i) GUC da org A ativo → canais/mensagens da org A visíveis; (ii) GUC ausente/vazio → zero linhas (fail-closed, sem fallback permissivo); (iii) GUC da org B consultando canal/mensagem da org A → zero linhas; (iv) mutation test com policy permissiva `USING (true)` apenas no DB descartável → a asserção cross-org DEVE falhar, provando que o teste não é vácuo; restaurar a policy e aplicar `NO FORCE` + `DISABLE ROW LEVEL SECURITY` + `DROP POLICY`, confirmando o baseline. Adicionalmente, verificar que o GUC não persiste após `COMMIT`/`ROLLBACK` (mesma conexão do pool, novo statement → zero linhas) e que a transação de notificação de resposta usa GUC próprio. **Resultado esperado**: (i) >0 linhas, (ii) 0, (iii) 0, (iv) asserção cross-org falha sob policy permissiva e volta a 0 após restauração; baseline de contagens registrado e restaurado. **Automatizável?**: sim (script de prova em DB descartável). **Superfície**: PostgreSQL 18 descartável; `flora-core/src/rls.rs`; tabelas `channels`, `messages`, `notifications`. **Captura**: Bloco D.

5. **Gate determinístico** — **Ação**: `python3 scripts/ci/check_gate_integrity.py` (com `TMPDIR` gravável) na raiz da worktree. **Resultado esperado**: `gate-integrity: PASS`, `GATE_RC=0`, **11 legs / 92 pisos** e piso `messaging` = 5, nenhum outro piso alterado e nenhum `skipped` em required check; `FLOORS` e `run_leg` em lockstep (ADR-0003/0006). **Automatizável?**: sim. **Superfície**: `scripts/ci/check_gate_integrity.py`, `.github/workflows/rust.yml`. **Captura**: Bloco E.

6. **Higiene de diff** — **Ação**: `git diff --check` e `git status --short` na worktree. **Resultado esperado**: RC 0, sem erros de whitespace, e apenas os paths do ciclo alterados (código do slice `channels`/`messages`, os três repositórios, e os dois artefatos de validação: `specs/131-rls-channels/spec.md`, `.specify/validations/131-rls-channels/test-roadmap.md`); nenhuma mudança em migrations, policies, workflows fora de floors, credenciais ou frontend. **Automatizável?**: sim. **Superfície**: worktree isolada inteira (inspeção). **Captura**: Bloco F.

## Capturas (preenchidas apenas após execução)

> Todos os blocos abaixo estão `PENDENTE`/`[NV]`. O orquestrador cola a saída literal; nenhum valor é inventado.

### Bloco A — Estrutura da migração

```
Status: PENDENTE [NV]
Comando(s): inspeção de flora-api/src/routes/channels.rs + git diff
Saída: [NV]
```

### Bloco B — fmt / clippy

```
Status: PENDENTE [NV]
Comando: cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings
RC: [NV]
Saída: [NV]
```

### Bloco C — contratos messaging

```
Status: PENDENTE [NV]
Comando: cargo test -p flora-tests 'contract::messaging::db_' -- --ignored --test-threads=1
Resultado: [NV] (esperado: 5 passed / 0 failed)
```

### Bloco D — prova GUC / fail-closed / cross-org

```
Status: PENDENTE [NV]
(i) GUC org A ativo: [NV]
(ii) GUC ausente/vazio: [NV] (esperado 0)
(iii) GUC org B x dados org A: [NV] (esperado 0)
(iv) mutation policy USING(true) -> asserção falha: [NV]
Baseline restaurado (NO FORCE + DISABLE + DROP POLICY): [NV]
Persistência pós COMMIT/ROLLBACK: [NV] (esperado 0)
```

### Bloco E — gate integrity

```
Status: PENDENTE [NV]
Comando: python3 scripts/ci/check_gate_integrity.py
GATE_RC: [NV] (esperado 0)
Saída: [NV] (esperado gate-integrity: PASS, 11 legs / 92 pisos, messaging=5)
```

### Bloco F — higiene

```
Status: PENDENTE [NV]
Comando: git diff --check && git status --short
RC: [NV]
Paths alterados: [NV]
```

## Rollback

1. Reverter a migração do slice por commit reverso explícito (`git revert <sha>`), sem `git push --force` nem `--force-with-lease` (**NO FORCE**).
2. Se uma prova tiver aplicado policies no DB descartável: `ALTER TABLE channels NO FORCE ROW LEVEL SECURITY;`, `ALTER TABLE messages NO FORCE ROW LEVEL SECURITY;` e depois `DISABLE ROW LEVEL SECURITY` seguido de `DROP POLICY flora_tenant_isolation ON channels;` / `ON messages;` — nunca em runtime/produção (ADR-0006 §4); `NO FORCE` sozinho não desliga RLS.
3. **Manter** os filtros `WHERE organization_id = ?` / comparações `organization_id != org_id` da aplicação e as guardas `tenant::ensure_*_in_org` originais: nunca saíram e continuam sendo a fronteira de isolamento primária (ADR-0005).
4. Nenhuma `DELETE`, `UPDATE`, `TRUNCATE`, migration reversa, troca de credencial, mudança de required check ou deploy faz parte do rollback. Snapshot do DB descartável é evidência, não é restaurado cegamente.
5. Reexecutar os passos 2–5 após o rollback e anexar as saídas ao artefato de evidência do ciclo, mantendo `PENDENTE`/`[NV]` para o que não for reexecutado.
