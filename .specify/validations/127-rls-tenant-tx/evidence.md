# Evidence — ciclo 127 wrapper de transação tenant (Fase 0 RLS)

**Data/hora**: 2026-11-30T01:55:05Z · **Base**: `github/dev@dbf4d34b9b` · **Worktree**: `.specify/queue/worktrees/rls-fase0-20261130` · **Branch**: `feature/127-rls-tenant-tx`

Roteiro: `.specify/validations/127-rls-tenant-tx/test-roadmap.md`. Superfície: CLI/DB (PG18 descartável em `127.0.0.1:15437`, container `flora-rls-proof-20261130`). Nenhuma credencial real; token de teste sintético; nenhuma policy aplicada em runtime.

| Passo | Ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | Estrutura do wrapper | `flora-core/src/rls.rs` com `begin_tenant`, `TenantTx`, `executor`, `reassert`, `commit`, `rollback`; `pub mod rls;` em `lib.rs` | PASS | Bloco A |
| 2 | `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings` | `FMT_RC=0`; `Finished dev profile`; `CLIPPY_RC=0` (após 3 rodadas corretivas de lint) | PASS | Bloco B |
| 3 | Contratos unitários/DB do slice tasks | `running 7 tests`; `7 passed; 0 failed` em 3,41 s | PASS | Bloco C |
| 4 | Prova RLS em PG18 descartável (`flora_app`, sem `BYPASSRLS`) | GUC válido → 1 linha; sem GUC → 0; cross-org → 0; mutation → 1; restaurado → 0; rollback → baseline 2 | PASS | Bloco D |
| 5 | `python3 scripts/ci/check_gate_integrity.py` | `gate-integrity: PASS`, 11 legs / **92** pisos, `GATE_RC=0` | PASS | Bloco E |
| 6 | Higiene: `git diff --check` | `DIFFCHECK_RC=0` | PASS | Bloco F |

## Bloco A — wrapper

```rust
pub async fn begin_tenant(pool: &PgPool, org_id: Uuid) -> Result<TenantTx<'_>>
pub fn executor(&mut self) -> &mut PgConnection
pub async fn reassert(&mut self) -> Result<()>
pub async fn commit(self) -> Result<()>
pub async fn rollback(self) -> Result<()>
```

Primeira instrução da transação: `SELECT set_config('app.current_organization_id', $1, true)`. Nenhum `SET`, `set_config(...,false)`, fallback permissivo, `unwrap`/`expect`/`panic`/`unsafe`/`#[allow]`. `cargo check -p flora-core` → `0 errors` (`CHECK_RC=0`).

## Bloco B — lint/format

Correções determinísticas aplicadas por agentes corretivos, cada uma verificada pelo orquestrador:
- `flora-core/src/rls.rs:19` — `let _ =` para `-D unused-results`.
- `flora-core/src/rls.rs:54` e `flora-core/src/services/task_service.rs:250` — `explicit_auto_deref` / `needless_borrow`.
- `flora-api/src/routes/tasks.rs:404` — remoção de `let _ =` (`let_unit_value` / `ignored_unit_patterns`).
- `flora-tests/src/contract/tasks.rs:56,75,79,507,510` — `Uuid::now_v7()` e `&mut tx`.
- `cargo fmt --all` aplicada uma vez pelo orquestrador sobre a união dos arquivos alterados.

## Bloco C — contratos DB

```
$ cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1
running 7 tests
test contract::tasks::db::db_task_create_and_get_roundtrip ... ok
test contract::tasks::db::db_task_cross_org_workspace_rejected ... ok
test contract::tasks::db::db_task_missing_tenant_guc_hides_existing_ids ... ok
test contract::tasks::db::db_task_patch_status_and_assignee_tristate ... ok
test contract::tasks::db::db_task_soft_delete_hides_from_get ... ok
test contract::tasks::db::db_task_tenant_guc_scoped_list_returns_own_org_ids ... ok
test contract::tasks::db::db_task_tenant_guc_wrong_org_hides_cross_org_ids ... ok
test result: ok. 7 passed; 0 failed; 121 filtered out; finished in 3.41s
DBTEST_RC=0
```

## Bloco D — prova RLS (DB descartável)

Papéis: `flora_app` (`rolcanlogin=t`, `rolbypassrls=f`), `flora_owner` (`f/f`). Nove tabelas com `relrowsecurity=t`, `relforcerowsecurity=t`, 9 policies `flora_tenant_isolation`.

```
(i)   GUC org A  -> guc_a = 1                 (esperado >0)
(ii)  sem GUC    -> sem_guc = 0               (fail-closed)
(iii) GUC org B sobre task A -> cross_org = 0
MUTAÇÃO (policy permissiva USING(true)): mutation_cross_org = 1  <-- prova que a policy filtrava
RESTAURADO: restored_cross_org = 0
ROLLBACK (NO FORCE + DISABLE + DROP POLICY): baseline_sem_guc = 2
```

Duas correções de desenho descobertas na execução e registradas em `db-proof-plan.md`:
1. **Somente policies `AS RESTRICTIVE` negam todas as linhas** — foi necessária uma policy `AS PERMISSIVE` com a **mesma expressão GUC** para que o cenário (i) retornasse linhas; a combinação AND mantém fail-closed.
2. **`NO FORCE` não desliga `ENABLE ROW LEVEL SECURITY`** — o rollback só voltou ao baseline após `ALTER TABLE tasks DISABLE ROW LEVEL SECURITY`.

## Bloco E — gate

```
gate-integrity: PASS
  ok  4 required jobs present and non-vacuous
  ok  all 11 db contract floors intact (92 total)
GATE_RC=0
```

O piso do leg `tasks` passou de **4 para 7** em lockstep (`scripts/ci/check_gate_integrity.py:49` e `.github/workflows/rust.yml:117`), porque três contratos `db_` foram acrescentados. Nenhum outro piso, required check ou proteção foi alterado.

## Bloco F — higiene

`git diff --check` → RC 0. Nenhum merge, push, deploy, tag, force-push ou mudança de proteção executado até aqui.

## [NV]

- CI remoto no head do PR (a executar após push); required checks remotos são a autoridade de merge.
- ACR independente (a executar antes do merge em `dev/`).
- Fase 2 (p95/latência com carga sintética) e Fase 4 (promoção em runtime, deploy, credenciais, tag) — continue com o SWE.
- Efeitos em produção eEstado de RLS em produção.
