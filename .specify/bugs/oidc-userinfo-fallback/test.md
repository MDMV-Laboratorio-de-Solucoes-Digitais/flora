# Testes — fallback userinfo de claims (2026-12-15)

## Roteiro executado (local, worktree `oidc-userinfo-fix`)

| Passo | Comando | Resultado `[EV]` |
|---|---|---|
| Formato | `cargo fmt --all -- --check` | exit 0 (após 3 ajustes de lint: qualificação de `Result`, `unused-results`, closures redundantes) |
| Testes OIDC | `cargo test -p flora-api oidc` | 20 passed (16 anteriores + 4 novos: preenche ausentes com mesmo `sub`; ignora `sub` divergente; nunca sobrescreve presente/`false`; não pareia e-mail/veredito de fontes distintas) |
| Lint | `cargo clippy -p flora-api --all-targets -- -D warnings` | exit 0, 0 ocorrências em `oidc.rs` |
| Consumidores compilam | `cargo check -p flora-tests --tests` | exit 0 |

Primeira corrida nem compilava: `OidcDiscovery` não tinha o campo
`userinfo_endpoint` — campo adicionado com validação de transporte.

## Prova viva pós-merge (operacional)

1. Merge em `dev` → imagem `flora:staging` nova publicada.
2. Painel: Redeploy de `Flora - Staging (GHCR)` (envs já aplicadas).
3. Nova tentativa SSO: esperado login concluído (userinfo preenche
   `email_verified` a partir do endpoint; log mostra
   `New/Existing user via OIDC`) ou WARN nomeando o próximo ramo.

## Rollback

Reverter volta a depender exclusivamente dos claims do ID token
(comportamento atual em produção de staging até o merge).
