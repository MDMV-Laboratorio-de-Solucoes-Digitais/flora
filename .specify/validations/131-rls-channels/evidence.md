# Evidência — ciclo 131: canais e mensagens na transação tenant (RLS Fase 0d)

**Data de execução**: 2026-12-01 (UTC) · **Base**: `github/dev@6f8f6ddc66` · **Reconciliação**: `github/main@3a0c5312f6` (fast-forward) · **Branch**: `feature/131-rls-channels` · **Commit de código**: `584ea9251d` · **Worktree**: `.specify/queue/worktrees/rls-channels-20261130` · **DB**: PostgreSQL 18.7 descartável em `127.0.0.1:15433/flora_131` (sem dado de produção).

Superfície de teste: CLI/SQL/HTTP (workspace Rust + contratos DB). **Captura de tela dispensada** — o incremento é backend-only e a política RLS não é aplicada em runtime (ADR-0006); não há efeito visual observável. As capturas abaixo são saídas de terminal verbatim.

## Tabela passo → ação → saída observada → resultado

| # | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Estrutura: `grep -c 'begin_tenant' flora-api/src/routes/channels.rs` | `8` (7 call sites: 6 handlers + `maybe_notify_reply`; mais 1 import) | PASS |
| 2 | Estrutura: `grep -c 'PgChannelRepository::new\|PgMessageRepository::new\|PgNotificationRepository::new' ...channels.rs` | `0` | PASS |
| 3 | Estrutura: `grep -c '_in_tx'` nos repositórios | channel `3`, message `6`, notification `6` | PASS |
| 4 | `cargo fmt --all -- --check` | RC 0 | PASS |
| 5 | `cargo clippy --workspace --all-targets -- -D warnings` | `Finished`, RC 0 | PASS |
| 6 | `cargo test --workspace` | 36 + 21 + 36 passed; 92 ignored; RC 0 | PASS |
| 7 | `cargo test -p flora-tests 'contract::messaging::db_' -- --ignored --test-threads=1` | `cargo test: 5 passed, 123 filtered out`, RC 0 | PASS |
| 8 | Prova RLS descartável (i)–(vi), abaixo | 1/1, 0/0, 0/0, mutação 1, restaurado 0, GUC vazio | PASS |
| 9 | `python3 scripts/ci/check_gate_integrity.py` | `all 11 db contract floors intact (92 total)`, RC 0 | PASS |
| 10 | `cargo deny check bans licenses sources` | `bans ok, licenses ok, sources ok`, RC 0 | PASS |
| 11 | `git diff --check` | RC 0 | PASS |
| 12 | Frontend inalterado em `github/dev`: `bun run check && bun run lint && bun run test:unit -- --run --project server && bun run build` | 0 errors/0 warnings; Prettier ok; 22 files / 91 tests passed; build `✔ done`; RC 0 | PASS |
| 13 | Baseline do DB descartável após a prova | `0` policies, `0` role `flora_app_131`, `relrowsecurity=false` | PASS |

## Capturas de terminal

### Estrutura e lints (passos 1–5)

```
8
0
flora-core/src/repositories/channel_repository.rs:3
flora-core/src/repositories/message_repository.rs:6
flora-core/src/repositories/notification_repository.rs:6
FMT_CHECK_RC=0
CLIPPY_RC=0
```

### Workspace tests e contratos (passos 6–7)

```
running 36 tests
test result: ok. 36 passed; 0 failed; 0 ignored; ...
running 21 tests
test result: ok. 21 passed; 0 failed; ...
running 128 tests
test result: ok. 36 passed; 0 failed; 92 ignored; ...
TEST_RC=0
cargo test: 5 passed, 123 filtered out (1 suite, 2.17s)
DBTEST_RC=0
```

### Prova RLS em PG18 descartável (passo 8)

```
--- (i) GUC org A active: org A rows visible ---
 channels_visible_as_a  1
 messages_visible_as_a  1
--- (ii) GUC absent: fail-closed, zero rows ---
 channels_no_guc  0
 messages_no_guc  0
--- (iii) GUC org B: org A channel/message invisible ---
 channel_a_seen_as_b  0
 message_a_seen_as_b  0
--- (iv) mutation: permissive USING(true) must make (iii) fail ---
 channel_a_seen_with_mutation  1
--- (v) restore restrictive policy: cross-org back to 0 ---
 channel_a_seen_after_restore  0
--- (vi) transaction-local GUC does not leak after COMMIT ---
 guc_after_commit  (vazio)
RC=0
```

Interpretação: (i) a policy deixa passar somente a org do GUC; (ii) sem GUC o resultado é zero linhas (fail-closed); (iii) a org B não vê o canal/mensagem da org A; (iv) ao trocar a policy restritiva por uma permissiva `USING (true)` apenas no DB descartável, a asserção cross-org passa a retornar 1 — logo o teste não é vácuo; (v) restaurada a policy, volta a 0; (vi) o GUC é transaction-local e não vaza após o commit. Papéis sem `BYPASSRLS`; nenhuma policy aplicada em runtime; baseline restaurado no passo 13.

### Gate e higiene (passos 9–11)

```
  ok  job dependency-review present and non-vacuous
  ok  rust.yml contains 'cargo build --workspace'
  ok  rust.yml contains 'cargo test --workspace'
  ok  all 11 db contract floors intact (92 total)
DIFFCHECK_RC=0
bans ok, licenses ok, sources ok
DENY_RC=0
```

### Frontend inalterado (passo 12)

```
COMPLETED 4902 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
All matched files use Prettier code style!
 Test Files  22 passed (22)
      Tests  91 passed (91)
Copying assets
Compressing and hashing assets
✔ done
FRONTEND_RC=0
```

## `[NV]` — não observado ao vivo nesta execução

- Check-runs remotos no head do PR (CI GitHub) e eventual `db-tests` remoto.
- ACR independente e merge em `dev`; promoção `dev → main`; deploy em produção.
- Efeito de RLS em ambiente real (as políticas continuam inativas em runtime, por ADR-0006).
