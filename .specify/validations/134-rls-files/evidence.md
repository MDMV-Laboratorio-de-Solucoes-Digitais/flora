# Evidência — ciclo 134: files na transação tenant (RLS Fase 0g)

**Data de execução**: 2026-12-01 (UTC) · **Base**: `feffadb9c3` · **Branch**: `feature/134-rls-files` · **Worktree**: `.specify/queue/worktrees/rls-files-20261201` · **DB**: PostgreSQL 18.6 descartável (`127.0.0.1:5432/flora_134_*`), removido ao final.

## Tabela passo → ação → saída observada → resultado

| # | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | RC 0 | PASS |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | RC 0 (0 errors) | PASS |
| 3 | `cargo deny check bans licenses sources` | `bans ok, licenses ok, sources ok`; RC 0 | PASS |
| 4 | `cargo test --workspace` | 55 + 36 + 21 + 36 = **148 passed, 0 failed, 92 ignored**; RC 0 | PASS |
| 5 | `cargo test -p flora-tests 'contract::files::db_' -- --ignored --test-threads=1` | **8 passed, 0 failed**, 120 filtered; 3.56 s | PASS |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | `gate-integrity: PASS`; 11 legs / 92 pisos | PASS |
| 7 | Prova RLS descartável (i)–(vi) | ver bloco abaixo | PASS |
| 8 | `git diff --check` | RC 0 | PASS |
| 9 | Frontend | N/A — incremento backend-only, nenhum path de frontend alterado | N/A |

## Contratos de arquivos (8/8)

`db_upload_download_and_get_metadata_happy_path`, `db_upload_rejects_workspace_not_in_org`, `db_cross_org_cannot_read_download_delete`, `db_upload_requires_workspace_and_rejects_empty_file`, `db_delete_owner_and_non_owner_behavior`, `db_legacy_metadata_upload_validates_workspace_in_org`, `db_list_files_scoped_to_workspace_and_org`, `db_aggregate_quota_rejects_second_upload`.

## Prova RLS em PG18 descartável

```
--- (i) GUC org A active
11111111-1111-1111-1111-111111111111
1
1
--- (ii) no GUC
0
--- (iii) GUC org B sees only B
22222222-2222-2222-2222-222222222222
1
0
--- (iv) mutation permissive policy -> cross-org visible (non-vacuous)
22222222-2222-2222-2222-222222222222
1
--- (v) restore restrictive policy -> cross-org 0
22222222-2222-2222-2222-222222222222
0
--- (vi) transaction-local GUC after commit
11111111-1111-1111-1111-111111111111
EMPTY
```

A policy foi criada apenas no DB descartável (`ENABLE ROW LEVEL SECURITY` + `CREATE POLICY files_tenant_probe`), o role `flora_probe_134` não tinha `BYPASSRLS`, e o DB foi removido ao final. Nenhum DDL de policy foi aplicado em runtime/produção.

## Interpretação

- (i) GUC A ativo: o role não-superuser vê 1/1 linha de A.
- (ii) sem GUC: 0 linhas (fail-closed).
- (iii) GUC B: vê 1 linha de B, 0 de A.
- (iv) `USING (true)` no DB descartável: 1 linha de A visível sob GUC B — prova de não vacuidade.
- (v) policy restritiva restaurada: 0 de A sob GUC B.
- (vi) GUC transaction-local não vaza após commit: `EMPTY`.

## ACR remediation — 2026-12-01T06:15Z

The independent ACR returned `needs_changes` with four actionable findings. They were fixed in `699dc01fb5` and the verification was repeated:

- **Finding 1 (high)**: all post-staging multipart errors now share one cleanup path; a new assertion sends `file` followed by an invalid `workspace_id` and proves the storage directory has 0 blobs after the 422.
- **Finding 2 (medium)**: `reassert`/handler failure rolls back and removes staged bytes; an ambiguous commit failure keeps the bytes and logs for reconciliation.
- **Finding 3 (medium)**: stored bytes are removed only after the soft-delete transaction commits; `soft_delete_file_in_tx` returns the metadata, and the route calls `delete_stored_file` after `finish_tenant_tx`.
- **Finding 4 (low)**: membership is checked before the workspace/file validation on upload/list, preserving the previous 403 ordering for non-members.
- **Info**: removed the unused `upload_file_in_tx`; release SemVer is explicitly documentary; the pooled GUC helper is complementary to the stronger `psql` proof (vi), which uses a single session and is not dependent on pool connection reuse.

Re-run after the fix: `cargo fmt --all -- --check` RC 0; `clippy -D warnings` RC 0; `cargo test --workspace` **148 passed / 0 failed / 92 ignored**; `contract::files::db_` **8 passed / 0 failed** (2.79 s); `check_gate_integrity.py` **PASS 11 legs / 92**; `cargo deny` RC 0.

## `[NV]`

CI remoto no head do PR, ACR independente, merge em `dev`, atualização do PR #460 (`dev→main`) e efeitos de produção. RLS segue inerte em runtime.
