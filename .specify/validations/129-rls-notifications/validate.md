# Validação — 129: notificações na transação tenant

**Data**: 2026-11-30T12:38:30Z · **Base**: `github/dev@6ee5e824f1` · **Worktree**: `.specify/queue/worktrees/rls-notifications-20261130`

**Veredito: APROVADO com ressalva `[NV]`**

## Evidência executada `[EV]`

- `cargo fmt --all -- --check` → RC 0.
- `cargo clippy --workspace --all-targets -- -D warnings` → `Finished`, RC 0.
- `cargo test -p flora-tests 'contract::notifications::db_notifications::db_' -- --ignored --test-threads=1` → 6 passed, 0 failed.
- `python3 scripts/ci/check_gate_integrity.py` → PASS, 11 legs / 92 pisos, RC 0.
- `git diff --check` → RC 0.
- PostgreSQL 18 descartável em `127.0.0.1:15439`, sem dado de produção e sem policy aplicada em runtime.

## Comportamento provado

Quatro handlers de notificações executam todas as consultas de membership/notification dentro da transação tenant, com GUC derivado de `require_org()`. Contrato estendido prova que notificações de outra organização ficam invisíveis na listagem, no filtro unread e na checagem GUC-aware, e que `mark_all_as_read_in_organization_in_tx` afeta somente a org corrente. APIs HTTP, DTO, paginação e status codes permanecem idênticos.

## Portarias

- **R1** — escolha e DoD registradas em `.specify/memory/STATE.md:1643-1649` antes do Bloco 6.
- **R3** — zero esclarecimentos pendentes; alinhamento de assinaturas feito por mensagem direta a agente par.
- **R4** — este `validate.md` precede `release.md`.
- **R5** — nenhum bug reportado em `.specify/bugs/` acionado neste ciclo.
- **R7** — ver `release.md` do ciclo 129.

## `[NV]`

Check-runs remotos no head do PR, ACR independente, promoção `dev→main` e efeitos em produção.
