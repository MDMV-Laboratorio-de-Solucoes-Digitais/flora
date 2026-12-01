# Validação — 130: herança e consolidação do workspace

**Data**: 2026-11-30 · **Base**: `github/dev@2d5c33b5fd` (pós-PR `#452`) · **Branch**: `chore/130-inherit-and-consolidate`

**Veredito: APROVADO com ressalva `[NV]` (CI remoto do PR 130 e poda pós-merge)**

## Escopo consolidado

1. Merge do PR `#452` (`feature/129-rls-notifications` → `dev`) e remoção da worktree `.specify/queue/worktrees/rls-notifications-20261130`.
2. Reconciliação de `github/main@45c2ce0de8` em `dev` (`git merge --no-edit`).
3. Integração de `chore/speckit-1.4.3-upgrade` (`aa7be315b8`, Spec Kit v1.4.3).
4. Unificação de `TenantTx` única por requisição em `flora-api/src/routes/notifications.rs` (ACR A2 do PR `#452`).
5. Preenchimento de `specs/128-rls-tenant-guards/spec.md` (ACR P3 do PR `#451`).
6. Alinhamento de `AGENTS.md` (11 legs / 92 contratos, `tasks 7`) e preservação dos ledgers append-only (`docs/PROGRESSO.md`, `.specify/memory/STATE.md`).

## Evidência executada `[EV]`

| Gate | Comando / Escopo | Resultado |
|---|---|---|
| Contratos DB (`notifications`) | `cargo test -p flora-tests 'contract::notifications::db_' -- --ignored --test-threads=1` (PG 18 `:15441`) | `6 passed; 0 failed` |
| Contratos DB (`tasks`) | `cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1` (PG 18 `:15441`) | `7 passed; 0 failed` |
| Formatação Rust | `cargo fmt --all -- --check` | `exit 0` |
| Clippy estrito | `cargo clippy --workspace --all-targets -- -D warnings` | `exit 0` |
| Supply chain | `cargo deny check bans licenses sources` | `bans ok, licenses ok, sources ok` |
| Build & Unit Rust | `cargo build --workspace && cargo test --workspace` | `148 passed; 0 failed` (`55+36+21+36`) |
| Oráculo de gate | `python3 scripts/ci/check_gate_integrity.py --remote` | `PASS` (11 legs / 92 pisos + `dev`/`main` match) |
| Workflows de deploy | `python3 scripts/ci/check_deploy_workflows.py` + `--self-test` | `PASS` |
| Higiene de diff & specs | `git diff --check github/dev..HEAD` e ausência de `[FEATURE NAME]` em `specs/*/spec.md` | `exit 0` |
| Frontend Svelte 5 | `bun run check && bun run lint && bun run test:unit -- --run --project server && bun run build` | `exit 0` |

## `[NV]`

- Execução remota dos checks do PR 130 no GitHub Actions, promoção humana `dev → main`, publicação de tag `vX.Y.Z` e efeitos em produção.
