# Evidência — ciclo 133: busca na transação tenant (RLS Fase 0f)

**Data de execução**: 2026-12-01 (UTC) · **Base**: `github/dev@dbf5f758c2` · **Branch**: `feature/133-rls-search` · **Commit de código**: `a68ee3f1ec` · **Worktree**: `.specify/queue/worktrees/rls-search-20261201` · **DB**: PostgreSQL 18.7 descartável em `127.0.0.1:15433/flora_133` (sem dado de produção).

Superfície: CLI/SQL/HTTP (workspace Rust + contratos DB). **Captura de tela dispensada** — incremento backend-only, RLS inerte em runtime (ADR-0006), sem efeito visual observável; as capturas são saídas de terminal verbatim.

## Tabela passo → ação → saída observada → resultado

| # | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Estrutura: `grep -c 'begin_tenant' flora-api/src/routes/search.rs` | `2` (1 import + 1 call site) | PASS |
| 2 | Estrutura: `grep -c 'db_pool' ...search.rs` | `1` (clone do pool para o repositório + wrapper) | PASS |
| 3 | Estrutura: `grep -c 'fetch_all(&mut \*executor)' ...search.rs` | `3` (messages/tasks/files) | PASS |
| 4 | `cargo fmt --all -- --check` | RC 0 | PASS |
| 5 | `cargo clippy --workspace --all-targets -- -D warnings` | RC 0 | PASS |
| 6 | `cargo test --workspace` | 55 + 36 + 21 + 36 = 148 passed; 92 + 1 ignored; RC 0 | PASS |
| 7 | `cargo test -p flora-tests 'contract::search::db_' -- --ignored --test-threads=1` | `cargo test: 8 passed, 120 filtered out`, RC 0 | PASS |
| 8 | Prova RLS descartável (i)–(vi), abaixo | 1/1/1, 0/0/0, 0/0/0, mutação 1, restaurado 0, GUC vazio | PASS |
| 9 | `python3 scripts/ci/check_gate_integrity.py` | `all 11 db contract floors intact (92 total)`, RC 0 | PASS |
| 10 | `cargo deny check bans licenses sources` | `bans ok, licenses ok, sources ok`, RC 0 | PASS |
| 11 | `git diff --check` | RC 0 | PASS |
| 12 | Baseline do DB descartável após a prova | `0` policies, `0` role `flora_app_133`, `relrowsecurity=false` | PASS |
| 13 | `git diff --name-only` | rota + contrato + STATE; **nenhum frontend** | PASS |

## Capturas de terminal

### Estrutura e lints (passos 1–5)

```
2
1
3
FMT_OK
CLIPPY_RC=0
```

### Testes e contratos (passos 6–7)

```
test result: ok. 55 passed; 0 failed; 0 ignored; ...
test result: ok. 36 passed; 0 failed; 0 ignored; ...
test result: ok. 21 passed; 0 failed; 0 ignored; ...
test result: ok. 36 passed; 0 failed; 92 ignored; ...
TEST_RC=0
cargo test: 8 passed, 120 filtered out (1 suite, 2.52s)
DBTEST_RC=0
```

### Prova RLS em PG18 descartável (passo 8)

```
--- (i) GUC org A active: only org A rows visible ---
 messages_visible_as_a  1
 tasks_visible_as_a     1
 files_visible_as_a     1
--- (ii) GUC absent: fail-closed, zero rows ---
 messages_no_guc  0
 tasks_no_guc     0
 files_no_guc     0
--- (iii) GUC org B: org A rows invisible ---
 msg_a_seen_as_b   0
 task_a_seen_as_b  0
 file_a_seen_as_b  0
--- (iv) mutation: permissive USING(true) must make (iii) fail ---
 msg_a_seen_with_mutation  1
--- (v) restore restrictive policy: cross-org back to 0 ---
 msg_a_seen_after_restore  0
--- (vi) transaction-local GUC does not leak after COMMIT ---
 guc_after_commit  (vazio)
PROOF_RC=0
```

Interpretação: (i) as policies deixam passar somente a org do GUC nas três tabelas pesquisáveis; (ii) sem GUC, zero linhas; (iii) a org B não vê mensagem/tarefa/arquivo da org A; (iv) com policy permissiva `USING (true)` apenas no DB descartável a asserção cross-org retorna 1 — prova de não vacuidade; (v) restaurada, volta a 0; (vi) GUC transaction-local sem vazamento; baseline restaurado no passo 12.

### Gate e higiene (passos 9–11)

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
