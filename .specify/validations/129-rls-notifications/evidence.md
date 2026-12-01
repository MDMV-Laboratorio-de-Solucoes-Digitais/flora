# Evidence — ciclo 129: notificações na transação tenant

**Data/hora**: 2026-11-30T12:38:30Z · **Base**: `github/dev@6ee5e824f1` · **Worktree**: `.specify/queue/worktrees/rls-notifications-20261130` · **Branch**: `feature/129-rls-notifications`

Roteiro: `.specify/validations/129-rls-notifications/test-roadmap.md`. Superfície: CLI/DB (PostgreSQL 18 descartável em `127.0.0.1:15439`, container `flora-notif-proof-20261130`). Nenhuma credencial real, nenhuma policy aplicada em runtime.

| Passo | Ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | Estrutura do wrapper | 5 funções `*_in_tx` em `notification_repository.rs`; 4 handlers em `notifications.rs` com `begin_tenant` e `finish_tenant_tx` | PASS | Bloco A |
| 2 | `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings` | `FMT_RC=0`; `Finished dev profile`; `CLIPPY_RC=0` | PASS | Bloco B |
| 3 | Contratos DB | `running 6 tests`; `6 passed; 0 failed` em 2,68 s | PASS | Bloco C |
| 4 | Gate determinístico | `gate-integrity: PASS`, 11 legs / 92 pisos, `GATE_RC=0` | PASS | Bloco D |
| 5 | Higiene | `git diff --check` → RC 0 | PASS | Bloco E |

## Bloco A — implementação

Funções associadas em `PgNotificationRepository` (padrão de `PgTaskRepository`, `executor: &mut PgConnection` como primeiro parâmetro): `find_by_id_in_tx`, `find_unread_by_user_and_organization_in_tx`, `find_by_user_and_organization_in_tx`, `mark_as_read_in_tx`, `mark_all_as_read_in_organization_in_tx`. Trait e assinaturas antigas intactas.

Os handlers `ensure_member`, `list_notifications`, `mark_as_read` e `mark_all_as_read` abrem `begin_tenant` após `require_org()`, usam `ensure_user_in_org_in_tx` e as variantes `*_in_tx` com `tenant.executor()`, chamam `reassert()` antes de `commit()` e fazem `rollback()` preservando o erro. Nenhum `state.db_pool` em caminho de query.

## Bloco B — correções determinísticas

Quatro rodadas de verificação foram necessárias antes do verde:
1. `unused-qualifications`/`redundant closure` nos testes (padrão já visto no ciclo 128).
2. Chamadas `*_in_tx` feitas como método de instância; a API real são funções associadas — 7 chamadas corrigidas e `Pagination` passado por referência.
3. Nome `mark_all_as_read_in_tx` inexistente → `mark_all_as_read_in_organization_in_tx`.
4. Três `E0382`: `state` movido em `app(state)` (agora `state.clone()`) e `Option` consumido por `is_some_and`/`is_none_or` antes da formatação da mensagem (agora `as_ref()`).

Cada correção foi executada por agente corretivo e reverificada pelo orquestrador. Nenhum `#[allow]` foi adicionado.

## Bloco C — contratos

```
$ cargo test -p flora-tests 'contract::notifications::db_notifications::db_' -- --ignored --test-threads=1
running 6 tests
test ... db_notification_create_is_idempotent_for_unread_dedup ... ok
test ... db_notifications_org_scoped_target_url_and_read_all ... ok
test ... db_reply_creates_notification_for_parent_author ... ok
test ... db_self_reply_does_not_create_notification ... ok
test ... db_task_assignment_creates_notification_and_guards ... ok
test ... db_task_unassign_no_notification_and_unread_dedup ... ok
test result: ok. 6 passed; 0 failed; 122 filtered out; finished in 2.68s
DBTEST_RC=0
```

O teste `db_notifications_org_scoped_target_url_and_read_all` foi estendido com: notificações concretas em duas orgs, GUC colado à org A verificado no mesmo executor, listagem e unread-filter sem vazamento da org B, `find_by_id` com checagem GUC-aware, e `mark_all_as_read_in_organization_in_tx` afetando somente a org A. Nenhuma nova função `db_` — piso `notifications=6` preservado.

## Bloco D — gate

```
gate-integrity: PASS
  ok  all 11 db contract floors intact (92 total)
GATE_RC=0
```

## Bloco E — higiene

`git diff --check` → RC 0. Nenhum merge, push, deploy, tag, force-push ou mudança de proteção executado até aqui.

## [NV]

CI remoto no head do PR, ACR independente, promoção `dev→main`, efeitos de produção e estado de RLS em produção. Reconciliação `main→dev` pendente porque `github/main=45c2ce0de8` (promoção do PR 450 pelo SWE) não é ancestral de `github/dev=6ee5e824f1`.
