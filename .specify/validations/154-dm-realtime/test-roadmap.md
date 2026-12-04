# Test Roadmap - 154: realtime de DMs

## Escopo

FR-001..FR-008, T001..T008. Superfícies: Rust (hub/WS/REST), HTTP (POST DM), WebSocket (SubscribeDm/NewDirectMessage), UI (`/dms`), banco (sem migration).

## Pré-condições

- PostgreSQL 18 em `127.0.0.1:5432`, seed `dev-seed.sql`, sessões de Alice e Bob.
- Worktree `.specify/queue/worktrees/154-dm-realtime`, branch `feature/154-dm-realtime`.
- `node_modules` do frontend compartilhado por symlink (runtime, gitignored).

## Roteiro

| # | Ação | Resultado esperado | Superfície | Automatizável | Captura |
|---|---|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | exit 0 | Rust | sim | terminal |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 | Rust | sim | terminal |
| 3 | `cargo test -p flora-api --lib` | testes novos de serialização passam | Rust | sim | terminal |
| 4 | `bun run check` em `apps/frontend` | 0 erros/0 warnings | TS/Svelte | sim | terminal |
| 5 | `bun run lint` | Prettier/ESLint limpos | TS/Svelte | sim | terminal |
| 6 | `bun run test:unit -- --run --project server` | websocket unit passa | Vitest | sim | terminal |
| 7 | `bun run build` | build ok | SvelteKit | sim | terminal |
| 8 | E2E smoke, passo 7e | Alice vê `e2e rt <suffix>` sem reload; um artigo; Bob autenticado | Browser | sim | `19-dm-realtime.png` |
| 9 | E2E axe do passo 7c/7d | sem novas violações | Browser | sim | log WCAG |
| 10 | PR checks remotos | required verdes | CI | sim | URL do run |

## Segurança

- Bob tenta assinar apenas a conversa com Alice; a assinatura valida participante. Teste de não participante fica coberto pelo ramo `FORBIDDEN` e pela revisão; não há segundo usuário não participante no seed.
- Nenhum token é impresso; `bob.json` é runtime gitignored.

## Rollback

Reverter o merge; remover `role` não se aplica. Sem schema/dados. Clientes antigos ignoram os novos tipos.

## Evidência

Saídas reais em `.specify/validations/154-dm-realtime/evidence.md`; resumo no corpo do PR.
