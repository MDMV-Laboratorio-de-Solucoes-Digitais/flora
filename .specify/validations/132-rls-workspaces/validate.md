# Validação — 132: workspaces na transação tenant

**Data**: 2026-12-01 (UTC) · **Base**: `github/dev@1cbcf065f8` · **Branch**: `feature/132-rls-workspaces` · **Commit**: `31cf7ce0a7` · **Worktree**: `.specify/queue/worktrees/rls-workspaces-20261201`

**Veredito: APROVADO com ressalva `[NV]`**

## Evidência executada `[EV]`

- `cargo fmt --all -- --check` → RC 0.
- `cargo clippy --workspace --all-targets -- -D warnings` → RC 0 após refatorar o contrato para helpers (1ª execução reprovou por `clippy::too_many_lines`, 113/100).
- `cargo test --workspace` → 148 passed (55+36+21+36), 93 ignored, RC 0.
- `cargo test -p flora-tests 'contract::workspace::db::db_' -- --ignored --test-threads=1` → 3 passed, 0 failed.
- Prova RLS em PostgreSQL 18.7 descartável (`127.0.0.1:15433/flora_132`): GUC ativo 1/1 (workspaces/roles), sem GUC 0/0, cross-org 0/0, mutação permissiva 1, restaurada 0, GUC vazio após commit.
- `python3 scripts/ci/check_gate_integrity.py` → PASS, 11 legs / 92 pisos (`workspace=3`), RC 0.
- `cargo deny check bans licenses sources` → RC 0; `git diff --check` → RC 0.
- DB descartável restaurado ao baseline (0 policies, role removida, RLS desabilitado).

## Comportamento provado

Os seis handlers de `workspace.rs` executam associação, papel e workspace (list/get/create/update/delete) dentro de uma `TenantTx` derivada exclusivamente de `require_org()`, com `reassert()` antes do commit e rollback preservando o erro original. A validação de entrada continua no `validator` e a ordem de checagens/erros (403/404/422, `RoleNotFound`, `WorkspaceNotFound`) é a anterior. Os novos `*_in_tx` preservam SQL/bindings/mapeamento de erro; nenhum DTO, rota, status, migration, policy, credencial ou required check foi alterado.

## Portarias

- **R1** — escolha, critério e DoD registrados em `.specify/memory/STATE.md` antes do Bloco 6.
- **R3** — zero esclarecimentos pendentes; filtro de teste corrigido (`contract::workspace::db::db_`).
- **R4** — este `validate.md` precede `release.md`.
- **R5** — nenhum bug reportado em `.specify/bugs/` acionado (todos os reportados com correção mergeada; nenhum com reprodução aberta).
- **R7** — ver `release.md` do ciclo 132.

## `[NV]`

Check-runs remotos no head do PR, ACR independente, merge em `dev`, atualização do PR #456, promoção `dev→main` e efeitos em produção. RLS segue inativa em runtime.
