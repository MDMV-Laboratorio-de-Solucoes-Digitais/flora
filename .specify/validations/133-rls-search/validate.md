# Validação — 133: busca na transação tenant

**Data**: 2026-12-01 (UTC) · **Base**: `github/dev@dbf5f758c2` · **Branch**: `feature/133-rls-search` · **Commit**: `a68ee3f1ec` · **Worktree**: `.specify/queue/worktrees/rls-search-20261201`

**Veredito: APROVADO com ressalva `[NV]`**

## Evidência executada `[EV]`

- `cargo fmt --all -- --check` → RC 0.
- `cargo clippy --workspace --all-targets -- -D warnings` → RC 0.
- `cargo test --workspace` → 148 passed (55+36+21+36), 93 ignored, RC 0.
- `cargo test -p flora-tests 'contract::search::db_' -- --ignored --test-threads=1` → 8 passed, 0 failed.
- Prova RLS em PostgreSQL 18.7 descartável (`127.0.0.1:15433/flora_133`): GUC ativo 1/1/1 (messages/tasks/files), sem GUC 0/0/0, cross-org 0/0/0, mutação permissiva 1, restaurada 0, GUC vazio após commit.
- `python3 scripts/ci/check_gate_integrity.py` → PASS, 11 legs / 92 pisos (`search=8`), RC 0.
- `cargo deny check bans licenses sources` → RC 0; `git diff --check` → RC 0.
- DB descartável restaurado ao baseline (0 policies, role removida, RLS desabilitado).

## Comportamento provado

O handler `GET /api/v1/search` executa a associação e as três consultas FTS (messages/tasks/files) dentro de uma única `TenantTx` derivada exclusivamente de `require_org()`, com `reassert()` antes do commit e rollback preservando o erro original. `search_pg` recebe o executor da transação; SQL, bindings, ordenação, limite (20/50), normalização de tipos, short-circuit de query vazia, resposta e `source: "postgres"` permanecem idênticos. Nenhum DTO, rota, status, migration, policy, credencial ou required check foi alterado.

## Portarias

- **R1** — escolha, critério e DoD registrados em `.specify/memory/STATE.md` antes do Bloco 6.
- **R3** — zero esclarecimentos pendentes; filtro de teste confirmado (`contract::search::db_`).
- **R4** — este `validate.md` precede `release.md`.
- **R5** — nenhum bug reportado em `.specify/bugs/` acionado (todos corrigidos/mergeados; nenhum com reprodução aberta).
- **R7** — ver `release.md` do ciclo 133.

## `[NV]`

Check-runs remotos no head do PR, ACR independente, merge em `dev`, atualização do PR #456, promoção `dev→main` e efeitos em produção. RLS segue inativa em runtime.
