# Testes — `aud` em lista no ID token (2026-12-15)

## Roteiro executado (local, worktree `oidc-aud-fix`)

| Passo | Comando | Resultado `[EV]` |
|---|---|---|
| Formato | `cargo fmt --all -- --check` | exit 0 (após `cargo fmt`; 2 diffs de formatação iniciais corrigidos) |
| Testes focais | `cargo test -p flora-api verifies_` | 2 passed (token válido com `aud` string; novo `verifies_token_with_audience_array` com `aud` lista, afirmando o `Vec` normalizado) |
| Lint | `cargo clippy -p flora-api --all-targets -- -D warnings` | exit 0; primeira corrida pegou a colisão `Result` do `flora_core` no helper — corrigida com qualificação explícita |
| Holdout compila | `cargo check -p flora-tests --tests` | exit 0 |

## Prova viva pós-merge (operacional)

1. Merge em `dev` → imagem `flora:staging` nova publicada.
2. Painel: Redeploy de `Flora - Staging (GHCR)` (envs já aplicadas).
3. Esperado: SSO completa em staging (Zitadel → callback → sessão →
   select-org/workspace). Se ainda falhar, a próxima camada é a
   verificação de claims (`email_verified`) — o log do container separa.

## Rollback

Reverter restaura `aud: String` (volta a rejeitar tokens com lista).
