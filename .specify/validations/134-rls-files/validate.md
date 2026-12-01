# Validação — 134: files na transação tenant

**Data**: 2026-12-01 (UTC) · **Base**: `feffadb9c3` · **Branch**: `feature/134-rls-files` · **Worktree**: `.specify/queue/worktrees/rls-files-20261201`

**Veredito: APROVADO com ressalva `[NV]`**

## Evidência executada `[EV]`

- `cargo fmt --all -- --check` → RC 0.
- `cargo clippy --workspace --all-targets -- -D warnings` → RC 0 (0 errors; warnings de deps não usadas são pré-existentes).
- `cargo deny check bans licenses sources` → `bans ok, licenses ok, sources ok`, RC 0.
- `cargo test --workspace` → **148 passed / 0 failed / 92 ignored**, RC 0.
- `cargo test -p flora-tests 'contract::files::db_' -- --ignored --test-threads=1` em PG18 descartável → **8 passed / 0 failed**.
- `python3 scripts/ci/check_gate_integrity.py` → **PASS**, 11 legs / 92 pisos (`files=8`).
- Prova RLS descartável: GUC A 1/1, sem GUC 0, GUC B 1/0, mutação `USING(true)` 1, restaurada 0, pós-commit EMPTY.
- `git diff --check` → RC 0; nenhum path de frontend, migration, workflow, credencial ou deploy alterado.

## Comportamento provado

Os seis handlers de `/api/v1/files` executam membership/workspace guards e operações de arquivo no `TenantTx` derivado de `require_org()`, com `reassert()` antes do commit e rollback preservando o erro. O upload faz staging dos bytes fora da transação e persiste metadata/quota em transação curta; em erro, o staging é removido best-effort. DTOs, rotas, status, headers, limites e quota permanecem idênticos.

## Portarias

- **R1** — decisão `go` em `.specify/assessments/134-rls-files/decision.md`.
- **R3** — nenhuma clarificação bloqueante; decisões registradas em `clarify.md`.
- **R4** — este `validate.md` precede `release.md`.
- **R5** — nenhum bug reportado em `.specify/bugs/` acionado.
- **R6/R7** — ver `release.md` e nota em `.specify/memory/STATE.md`.

## ACR remediation

The independent ACR (`needs_changes`, advisory) raised a staged-upload leak on post-staging multipart errors, pre-commit cleanup on `reassert` failure, blob deletion before the soft-delete commit, and membership/validation ordering. All four were fixed in `699dc01fb5`; the contract now includes a post-staging invalid-`workspace_id` scenario asserting 0 orphan blobs. Re-run: `cargo test --workspace` 148/0/92; `contract::files::db_` 8/8; gate PASS 11/92; fmt/clippy/deny RC 0.

## `[NV]`

Check-runs remotos no head do PR, ACR independente, merge em `dev`, atualização do PR #460 e promoção/deploy. RLS segue inativa em runtime.
