# Evidence — 202 holdout surplus audit + fixes

- Base: `github/dev@bb6aa8424`; branch `feat/202-holdout-drain`; data: 2026-12-10.
- Venue: CLI local; PG18 descartável (container de auditoria, DB `flora_202_check`).

## Auditoria de equivalência (passo 1)

Diff por arquivo `impl/flora-holdout` (commit `219d1e737`, base `24377d861`) × `github/dev`: **zero linhas** em todos os arquivos holdout, `lib.rs` e `docs/holdout-ws8-verification.md`; exceções: `support.rs` (1 linha — dev adicionou `id_token_hint: None` ao adaptar ao modelo do ciclo 166) e `oidc_mock.rs` (84 linhas — mock evoluído no ciclo 166, com `end_session_endpoint` anunciado via discovery e flag `advertise_end_session`). Inventário idêntico dos dois lados: 15 testes `holdout_*` (auth 4, membership 2, oidc 4, rls 1, tenant 4). Conclusão: o conteúdo preservado **já estava mergeado** via PR #747 (ciclo 190); o cherry-pick inicial deste ciclo abortou em conflito add/add — sem perda (worktree própria). A branch preservada permanece intocada (§2).

## Execução

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 2 (baseline) | `cargo test -p flora-tests holdout` em `bb6aa8424` | 3 passed / 12 ignored | baseline |
| 3 (baseline) | suíte ignorada em PG18 fresco (pré-fix) | **7 passed / 5 FAILED**: login binds (503 discovery), callback requires cookie (issuer morto), logout (coluna `id_token` inexistente), membership refresh (200 após remoção), rs512 (aceito) | RED |
| 2 (pós-fix) | `cargo test -p flora-tests holdout` | **6 passed / 0 failed / 9 ignored** (login-cookie, callback-cookie e rs512 des-ignorados e verdes) | PASS |
| 3 (pós-fix) | suíte ignorada em PG18 | **9 passed / 0 failed** | PASS |
| 4 | leg `contract::auth::db_` ignorada | **29 passed / 0 failed** (novo `db_refresh_after_membership_removal_rejected`) | PASS |
| — | `cargo test -p flora-api oidc` | 14 passed (verifier JWK-alg não quebra fixtures existentes) | PASS |
| 5 | `cargo fmt --all -- --check`; clippy `--workspace --all-targets -D warnings`; `check_gate_integrity.py` | PASS; PASS (exit 0); PASS — `all 15 db contract floors intact (157 total)` | PASS |
| 6 | CI remoto + ACR no PR | [NV] até a abertura; merge só com tríade | PENDING |

## Classificação das 5 falhas (baseline)

1. **membership refresh (bug real)**: `POST /auth/refresh` validava só a linha da sessão; membro removido ganhava token novo (200). Fix: recheck de membership no refresh (org não-nil) → 401 `SessionExpired`. Regressão contratual nova (`db_refresh_after_membership_removal_rejected`) + bump auth 28→29 nos três lugares (rust.yml/FLOORS/AGENTS count 157).
2. **rs512 × JWK RS256 (bug real, endurecimento)**: verifier aceitava alg allowlisted divergente do `alg` declarado no JWK. Fix: `jwk.common.key_algorithm`, quando presente, deve igualar o alg do header.
3. **login/callback cookie (teste obsoleto)**: testes usavam issuer default/morto; pós-166 o login faz discovery. Fix de teste: `MockOidcIdpServer` como issuer (mesmo padrão do teste de logout).
4. **logout (teste obsoleto)**: coluna real é `id_token_hint` (migração do ciclo 166) e a resposta é `end_session_url` (contrato entregue), não `id_token`/`logout_url` presumidos em dez/06. Fix de teste: nomes do contrato entregue; asserção de path via discovery (`/end_session`), não path Zitadel presumido.
