# Validação — 131: canais e mensagens na transação tenant

**Data**: 2026-12-01 (UTC) · **Base**: `github/dev@6f8f6ddc66` · **Branch**: `feature/131-rls-channels` · **Commit**: `584ea9251d` · **Worktree**: `.specify/queue/worktrees/rls-channels-20261130`

**Veredito: APROVADO com ressalva `[NV]`**

## Evidência executada `[EV]`

- `cargo fmt --all -- --check` → RC 0.
- `cargo clippy --workspace --all-targets -- -D warnings` → RC 0.
- `cargo test --workspace` → 36 + 21 + 36 passed, 92 ignored, RC 0.
- `cargo test -p flora-tests 'contract::messaging::db_' -- --ignored --test-threads=1` → 5 passed, 0 failed.
- Prova RLS em PostgreSQL 18.7 descartável (`127.0.0.1:15433/flora_131`): GUC ativo 1/1, sem GUC 0/0, cross-org 0/0, mutação permissiva 1 (asserção cross-org falha, prova de não vacuidade), restaurada 0, GUC vazio após commit.
- `python3 scripts/ci/check_gate_integrity.py` → PASS, 11 legs / 92 pisos (`messaging=5`), RC 0.
- `cargo deny check bans licenses sources` → RC 0; `git diff --check` → RC 0.
- Frontend inalterado: `bun run check` (0/0), `bun run lint`, `bun run test:unit -- --run --project server` (91 passed), `bun run build` — RC 0.
- PostgreSQL descartável restaurado ao baseline (0 policies, role removida, RLS desabilitado).

## Comportamento provado

Os seis handlers de `channels.rs` executam associação, workspace, canal, mensagem e notificação dentro de uma `TenantTx` derivada exclusivamente de `require_org()`, com `reassert()` antes do commit e rollback preservando o erro original. Os métodos `*_in_tx` preservam SQL, bindings, mapeamento de erro e status HTTP; a notificação de resposta continua best-effort em transação tenant própria após o commit da mensagem; o enriquecimento de autores (`users`) permanece fora do escopo RLS (ADR-0005). Nenhum DTO, rota, status, migration, policy, credencial ou required check foi alterado.

## Portarias

- **R1** — escolha, critério e DoD registrados em `.specify/memory/STATE.md` antes do Bloco 6.
- **R3** — zero esclarecimentos pendentes; semântica de guarda decidida e documentada no spec (FR-002).
- **R4** — este `validate.md` precede `release.md`.
- **R5** — nenhum bug reportado em `.specify/bugs/` acionado neste ciclo.
- **R7** — ver `release.md` do ciclo 131.

## `[NV]`

Check-runs remotos no head do PR, ACR independente, merge em `dev`, promoção `dev→main` e efeitos em produção. Nenhuma política RLS foi ativada em runtime.
