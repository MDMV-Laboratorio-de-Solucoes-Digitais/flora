# Test roadmap — 227 IdP→tenant wiring (spec 209)

Head sob teste: `feat/227-idp-tenant-wiring` (base `github/dev@726a3d7273`).
Pré-condições: PostgreSQL 18 descartável (banco fresco `flora_227`), Bun, Rust 1.98.1 (local 1.100).
Rollback: reverter o merge do PR ou desligar `FLORA_OIDC__IDP_ORG_CLAIM` (comportamento atual restaurado sem deploy de código).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p flora-tests 'contract::auth::db_' -- --ignored --test-threads=1` (ambas envs PG) | **34 passed / 0 failed** — incl. 3 casos novos: mapeado+membro resolve org, mapeado sem membership ⇒ nil, claim ausente ⇒ nil | sim |
| 2 | `cargo test -p flora-api oidc` (units) | PASS incl. `extract_idp_org_id_respects_configuration_and_claim_shape` (off/presente/ausente/não-string/branco) | sim |
| 3 | `cargo fmt --all -- --check` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo deny check bans licenses sources` + `cargo test --workspace` | exit 0 em todos | sim |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | PASS com `auth` 34 e total dinâmico **166** | sim |
| 5 | `bun run check && bun run lint && bun run test:unit -- --run --project server && bun run build` (apps/frontend) | exit 0; svelte-check 0/0 | sim |
| 6 | Capturas antes/depois | **N/A justificado**: nenhuma superfície visual muda (callback persiste `organization_id` invisível; a consequência — pular a tela de seleção — é provada pelos contratos HTTP do passo 1). Captura browser via mock IdP registrada como oportunidade futura (§7a do prompt) | não (dispensa registrada) |

Evidência em `evidence.md` (tabela passo→comando→saída→PASS/FAIL), com head SHA e incidentes.
