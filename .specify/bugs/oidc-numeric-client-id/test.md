# Testes — OIDC client_id numérico (2026-12-15)

## Roteiro executado (local, worktree `oidc-numeric-fix`)

| Passo | Comando | Resultado `[EV]` |
|---|---|---|
| Formato | `cargo fmt --all -- --check` | exit 0 |
| Testes novos | `cargo test -p flora-core oidc_credentials --lib` | 2 passed (numérico→string; string verbatim), 54 filtered |
| Lint | `cargo clippy -p flora-core --all-targets -- -D warnings` | exit 0 (warnings de manifesto pré-existentes, nenhuma em `oidc.rs`) |
| Oráculo | `python3 scripts/ci/check_gate_integrity.py` | ver corpo do PR (CI roda o oracle no head exato) |

Primeira corrida dos testes novos falhou com a fixture JSON incompleta
(campos obrigatórios ausentes — em produção o Figment os preenche do
`Default`); fixture completada e verde. Esse falso-verde de fixture foi o
motivo de a asserção ser sobre o `Result` inteiro, não só o campo novo.

## Prova viva pós-merge (operacional, fora deste PR)

1. Merge em `dev` → workflow de staging publica `flora:staging` nova.
2. Painel: envs OIDC em `Flora - Staging (GHCR)` **sem aspas** (valor puro do cofre) + Redeploy.
3. Esperado: container saudável (`/health/ready` 200), sem linhas
   `invalid type` no log; login OIDC de staging exercitado pelo operador.

## Rollback

Reverter o commit restaura o comportamento anterior; o contorno de aspas na
env continua funcionando como ponte independente do código.
