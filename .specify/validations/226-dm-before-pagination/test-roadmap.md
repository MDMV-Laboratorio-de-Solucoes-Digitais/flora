# Test roadmap — 226 DM before pagination (spec 208)

Head sob teste: `feat/226-dm-before-pagination` (base `github/dev@3609a901a4`).
Pré-condições: PostgreSQL 18 descartável (banco fresco `flora_226`), Bun, Rust 1.98.1.
Rollback: reverter o merge do PR (sem migração/dados).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p flora-tests contract::dms::db_dm_before_pagination_walks_backwards -- --ignored --test-threads=1` (ambas envs PG) | PASS: paginação backward 5→2→guarda, vazio no início, 422 inválido/combinado, 403 não-participante | sim |
| 2 | Leg completa `contract::dms::db_` (25) em PG18 fresco | 25 passed / 0 failed (regressão `after`/default intacta) | sim |
| 3 | `bun run test:unit -- --run --project server tests/unit/dmMessages.test.ts` | PASS incl. casos `prependDmMessages` (dedup/ordem/vazia) | sim |
| 4 | `cargo fmt --all -- --check` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo test --workspace` | exit 0 | sim |
| 5 | `bun run check && bun run lint && bun run build` (apps/frontend) | exit 0 / svelte-check 0 erros | sim |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | PASS com `dms` 25 e total dinâmico 163 | sim |
| 7 | Capturas antes/depois headless (Playwright, viewport 1280×800) da página `/dms`: antes = base pré-mudança, depois = head do PR, mesma conversa-fixture com >50 mensagens via stack local descartável | botão "Carregar mensagens antigas" visível só no depois; clique revela página anterior sem saltar o scroll | parcial (script local; não entra como check required) |

Evidência em `evidence.md` (tabela passo→comando→saída→PASS/FAIL→captura). Passo não automatizado vira `blocked` explícito, nunca PASS por conta própria.
