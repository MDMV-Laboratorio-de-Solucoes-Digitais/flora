# Testes — logs dos ramos de claims (2026-12-15)

## Roteiro executado (local, worktree `oidc-claims-log`)

| Passo | Comando | Resultado `[EV]` |
|---|---|---|
| Formato | `cargo fmt --all -- --check` | exit 0 |
| Testes OIDC | `cargo test -p flora-api oidc` | 16 passed (inclui rejeições existentes: nonce divergente, issuer/audiência erradas, tamper, kid desconhecido) |
| Lint | `cargo clippy -p flora-api --all-targets -- -D warnings` | exit 0, nenhuma ocorrência em `oidc.rs` |

## Prova viva pós-merge (operacional)

1. Merge em `dev` → imagem `flora:staging` nova publicada.
2. Painel: Redeploy de `Flora - Staging (GHCR)`.
3. Nova tentativa SSO em staging: o log do callback deve agora conter a
   linha WARN do ramo exato (`nonce mismatch` / `missing sub` /
   `email is not verified email_verified=…` / `missing email claim`)
   ou concluir com login (`New/Existing user via OIDC`).

## Rollback

Reverter remove os logs; nenhuma decisão de aceitação depende deles.
