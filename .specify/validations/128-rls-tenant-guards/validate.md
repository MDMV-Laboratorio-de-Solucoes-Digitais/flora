# Validação — 128: guards BOLA na transação tenant

**Data**: 2026-11-30 · **Base**: `github/dev@cfb3f76c2a` · **Worktree**: `.specify/queue/worktrees/rls-guards-20261130` · **Branch**: `feature/128-rls-tenant-guards`

**Veredito: APROVADO com ressalva `[NV]`**

## Evidência executada `[EV]`

- `cargo fmt --all -- --check` → RC 0.
- `cargo clippy --workspace --all-targets -- -D warnings` → `Finished`, RC 0 (após correções determinísticas de `unused-qualifications` e `redundant closure`).
- `cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1` → **7 passed, 0 failed**, 121 filtrados, 3,16 s. Nenhuma nova função `db_`: piso `tasks=7` preservado.
- `python3 scripts/ci/check_gate_integrity.py` → PASS, 11 legs / 92 pisos, RC 0.
- `git diff --check` → RC 0.
- PG18 descartável em `127.0.0.1:15438`: `set_config('app.current_organization_id', <uuid>, true)` + `ROLLBACK` deixa o placeholder como string vazia; os helpers de teste foram alinhados às policies (`NULLIF(current_setting(...), '')::uuid`), preservando fail-closed.

## Comportamento provado

`ensure_workspace_in_org_in_tx` e `ensure_user_in_org_in_tx` executam as consultas de `workspaces`/`memberships` no mesmo executor da transação tenant. Nos contratos, IDs concretos da própria org são aceitos e IDs da outra org são rejeitados com `Error::Validation { field: "workspace_id" }` / `"assignee_id"`, sob GUC ativo. Nenhuma policy ou `FORCE` foi aplicada em runtime.

## Portarias

- **R1** — `Veredito: go` do incremento registrado em `.specify/memory/STATE.md:1590-1596` (escolha 80/20 e DoD antes do Bloco 6).
- **R3** — zero esclarecimentos pendentes; decisões anteriores do SWE registradas em entrevista.
- **R4** — este `validate.md` precede `release.md`.
- **R5** — nenhum bug reportado em `.specify/bugs/` acionado neste ciclo; o P2 corrigido veio da ACR advisory do PR 446.
- **R7** — ver `release.md` do ciclo 128.

## `[NV]`

Check-runs remotos no head do PR, ACR independente, promoção `dev→main`, efeitos de produção e estado de RLS em produção. Nenhum valor secreto aparece neste artefato.
