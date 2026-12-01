# Evidência — ciclo 132: workspaces na transação tenant (RLS Fase 0e)

**Data de execução**: 2026-12-01 (UTC) · **Base**: `github/dev@1cbcf065f8` · **Branch**: `feature/132-rls-workspaces` · **Commit de código**: `31cf7ce0a7` · **Worktree**: `.specify/queue/worktrees/rls-workspaces-20261201` · **DB**: PostgreSQL 18.7 descartável em `127.0.0.1:15433/flora_132` (sem dado de produção).

Superfície: CLI/SQL/HTTP (workspace Rust + contratos DB). **Captura de tela dispensada** — incremento backend-only, RLS inerte em runtime (ADR-0006), sem efeito visual observável; as capturas são saídas de terminal verbatim.

## Tabela passo → ação → saída observada → resultado

| # | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Estrutura: `grep -c 'begin_tenant' flora-api/src/routes/workspace.rs` | `7` (1 import + 6 call sites) | PASS |
| 2 | Estrutura: `grep -c 'tenant.executor()' ...workspace.rs` | `17` consultas no executor | PASS |
| 3 | Estrutura: `grep -c 'workspace_service' ...workspace.rs` | `0` (handlers não usam mais o service) | PASS |
| 4 | `cargo fmt --all -- --check` | RC 0 | PASS |
| 5 | `cargo clippy --workspace --all-targets -- -D warnings` (1ª execução) | `error: this function has too many lines (113/100)` em `db_workspace_isolation_between_orgs` | FAIL → corrigido |
| 6 | Refatoração: helpers `assert_cross_org_workspace_mutations_forbidden` e `assert_tenant_guc_bound_and_not_leaked`; corpo do teste 31 linhas | — | PASS |
| 7 | `cargo clippy --workspace --all-targets -- -D warnings` (2ª execução) | RC 0 | PASS |
| 8 | `cargo test --workspace` | 55 + 36 + 21 + 36 = 148 passed; 92 + 1 ignored; RC 0 | PASS |
| 9 | `cargo test -p flora-tests 'contract::workspace::db::db_' -- --ignored --test-threads=1` | `cargo test: 3 passed, 125 filtered out`, RC 0 | PASS |
| 10 | Prova RLS descartável (i)–(vi), abaixo | 1/1, 0/0, 0/0, mutação 1, restaurado 0, GUC vazio | PASS |
| 11 | `python3 scripts/ci/check_gate_integrity.py` | `all 11 db contract floors intact (92 total)`, RC 0 | PASS |
| 12 | `cargo deny check bans licenses sources` | `bans ok, licenses ok, sources ok`, RC 0 | PASS |
| 13 | `git diff --check` | RC 0 | PASS |
| 14 | Baseline do DB descartável após a prova | `0` policies, `0` role `flora_app_132`, `relrowsecurity=false` | PASS |
| 15 | `git diff --name-only HEAD~1 HEAD` | seis arquivos Rust/manifest/lock, **nenhum frontend** | PASS |

## Capturas de terminal

### Estrutura e lints (passos 1–7)

```
7
17
0
FMT_OK
error: this function has too many lines (113/100)
... après refactor ...
CLIPPY_RC=0
```

### Testes e contratos (passos 8–9)

```
test result: ok. 55 passed; 0 failed; 0 ignored; ...
test result: ok. 36 passed; 0 failed; 0 ignored; ...
test result: ok. 21 passed; 0 failed; 0 ignored; ...
test result: ok. 36 passed; 0 failed; 92 ignored; ...
TEST_RC=0
cargo test: 3 passed, 125 filtered out (1 suite, 0.97s)
DBTEST_RC=0
```

### Prova RLS em PG18 descartável (passo 10)

```
--- (i) GUC org A active: only org A rows visible ---
 workspaces_visible_as_a  1
 roles_visible_as_a       1
--- (ii) GUC absent: fail-closed, zero rows ---
 workspaces_no_guc        0
 roles_no_guc             0
--- (iii) GUC org B: org A workspace/role invisible ---
 ws_a_seen_as_b           0
 role_a_seen_as_b         0
--- (iv) mutation: permissive USING(true) must make (iii) fail ---
 ws_a_seen_with_mutation  1
--- (v) restore restrictive policy: cross-org back to 0 ---
 ws_a_seen_after_restore  0
--- (vi) transaction-local GUC does not leak after COMMIT ---
 guc_after_commit         (vazio)
PROOF_RC=0
```

Interpretação: (i) a policy deixa passar somente a org do GUC (workspaces e roles); (ii) sem GUC, zero linhas; (iii) a org B não vê workspace/role da org A; (iv) com policy permissiva `USING (true)` apenas no DB descartável a asserção cross-org retorna 1 — prova de não vacuidade; (v) restaurada, volta a 0; (vi) GUC transaction-local sem vazamento; baseline restaurado no passo 14.

### Gate e higiene (passos 11–13)

```
  ok  rust.yml contains 'cargo build --workspace'
  ok  rust.yml contains 'cargo test --workspace'
  ok  all 11 db contract floors intact (92 total)
bans ok, licenses ok, sources ok
DENY_RC=0
DIFFCHECK_OK
```

## `[NV]`

- Check-runs remotos no head do PR (CI GitHub), incluindo o required `frontend-build` (nenhum arquivo de frontend mudou).
- ACR independente e merge em `dev`; atualização e nova observação de CI do PR #456 (`dev→main`); promoção e deploy em produção.
- Efeito de RLS em ambiente real (políticas continuam inativas, ADR-0006).
