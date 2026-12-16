# Testes — escritas secdef de usuário OIDC (2026-12-16)

## Roteiro executado (local, worktree `oidc-secdef-writes`)

| Passo | Comando | Resultado `[EV]` |
|---|---|---|
| Formato | `cargo fmt --all -- --check` | exit 0 |
| Testes OIDC | `cargo test -p flora-api oidc` | 20 passed |
| Lint | `cargo clippy -p flora-core -p flora-api -p flora-tests --all-targets -- -D warnings` | exit 0 (1ª corrida pegou indentação de doc-list no `main.rs`, corrigida) |
| Contrato compila | `cargo check -p flora-tests --tests` | exit 0 |
| Oráculo | `python3 scripts/ci/check_gate_integrity.py` | PASS — `all 15 db contract floors intact (171 total)` com o leg `tenant_isolation` em 12 |

O contrato novo é `#[ignore]` (leg DB do CI, PG18): sob role
`flora_rls_contract_app` sem GUC, insere usuário sem membership via
`flora_insert_user`, lê via lookup definer na mesma tx, bind CAS
(1º true, 2º false, uuid desconhecido false) e confere persistência
pós-commit como superuser.

## Prova viva pós-merge (operacional)

1. Merge em `dev` → imagem `flora:staging` nova; na subida, a migration
   nova roda no DB de staging (roles `flora_secdef`/`flora_app` já
   existem do flip) e o probe 16/16 libera o pool `flora_app`.
2. Painel: Redeploy de `Flora - Staging (GHCR)` (se o container subir
   saudável, o probe das 16 funções passou).
3. Nova tentativa SSO: esperado login concluído
   (`Existing user matched by email via OIDC` ou
   `New user registered via OIDC` no log).

## Rollback

Reverter o PR restaura INSERT/UPDATE pool-diretos e o probe 14 —
o JIT OIDC volta a falhar sob `flora_app` como hoje, sem tocar dados
já vinculados (binds persistidos são linhas normais de `users`).
