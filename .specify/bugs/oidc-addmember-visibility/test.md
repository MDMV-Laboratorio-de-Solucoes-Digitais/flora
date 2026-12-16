# Testes — visibilidade pré-membership no add-member (2026-12-16)

## Roteiro executado (local, worktree `oidc-addmember-fix`)

| Passo | Comando | Resultado `[EV]` |
|---|---|---|
| Formato | `cargo fmt --all -- --check` | exit 0 (após `cargo fmt`) |
| Compilação dos contratos | `cargo check -p flora-tests --tests` | exit 0 |
| Lint | `cargo clippy -p flora-core -p flora-api -p flora-tests --all-targets -- -D warnings` | exit 0 |
| Testes OIDC (regressão) | `cargo test -p flora-api oidc` | 20 passed |
| Oráculo | `python3 scripts/ci/check_gate_integrity.py` | PASS — `all 15 db contract floors intact (172 total)` |

O contrato novo é `#[ignore]` (leg DB do CI, PG18): roda sob a role de
contrato do módulo com GUC da org, prova o controle negativo
(invisível no SELECT direto), o lookup definer visível e o insert
definer na mesma tx tenant-scoped.

## Prova viva pós-merge (operacional)

1. Merge em `dev` → imagem `flora:staging` nova publicada.
2. Painel: Redeploy de `Flora - Staging (GHCR)`.
3. Admin local de staging: Configurações/Membros → adicionar
   `luis.granja@mdmv.com.br` (usuário existente, sem senha nova) com a
   função administrativa equivalente.
4. Logout + login SSO: a organização deve aparecer em `/select-org`
   (`Existing user logged in via OIDC` no log).

## Rollback

Reverter restaura SELECT/INSERT pool-diretos no add-member (volta a
falhar para usuários pré-membership sob `flora_app`, como hoje).
