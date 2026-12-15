# Testes — cookie de state cross-site (2026-12-15)

## Roteiro executado (local, worktree `oidc-cookie-fix`)

| Passo | Comando | Resultado `[EV]` |
|---|---|---|
| Formato | `cargo fmt --all -- --check` | exit 0 |
| Unitários novos | `cargo test -p flora-api cookie` | 3 passed (secure→`None+Secure`; insecure→`Lax` sem `Secure`; cleared espelha atributos) |
| Lint | `cargo clippy -p flora-api --all-targets -- -D warnings` | exit 0 após `const fn` no helper (primeira corrida pegou `missing_const_for_fn` em `routes/auth.rs:43`) |

## Prova viva pós-merge (operacional)

1. Merge em `dev` → imagem `flora:staging` nova publicada pelo workflow.
2. Painel: Redeploy de `Flora - Staging (GHCR)` + app Zitadel com
   Authentication Method alinhado ao `client_secret_post` do Flora
   (passo separado do operador, elimina a hipótese sequencial).
3. Esperado: login SSO completa (Zitadel → callback → sessão) em staging;
   se ainda falhar, o próximo diagnóstico é a linha `status=` do log
   `OIDC token exchange returned non-success status` no container.

## Rollback

Reverter restaura `Lax` em todos os casos (quebra split-origin sob sufixo
público, como hoje).
