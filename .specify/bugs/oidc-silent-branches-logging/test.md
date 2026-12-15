# Testes — logs em todos os ramos OIDC (2026-12-15)

## Roteiro executado (local, worktree `oidc-silent-fix`)

| Passo | Comando | Resultado `[EV]` |
|---|---|---|
| Varredura | script sobre `oidc.rs` (retornos sem `warn!` vizinho) | 0 silenciosos após o fix |
| Formato | `cargo fmt --all -- --check` | exit 0 (após `cargo fmt`) |
| Testes OIDC | `cargo test -p flora-api oidc` | 16 passed |
| Lint | `cargo clippy -p flora-api --all-targets -- -D warnings` | exit 0, 0 ocorrências em `oidc.rs` |

## Prova viva pós-merge (operacional)

1. Merge em `dev` → imagem `flora:staging` nova publicada.
2. Painel: Redeploy de `Flora - Staging (GHCR)`.
3. Nova tentativa SSO: o log do callback agora nomeia qualquer ramo de
   rejeição (ou conclui com login). Com a linha nomeada, a correção de
   configuração/código seguinte é de um passo só.

## Rollback

Reverter remove apenas os logs; nenhuma decisão depende deles.
