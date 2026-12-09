# Test roadmap — 189 channel-restore-ui

## Escopo
- IDs: FR-001..FR-006 (specs/189-channel-restore-ui/spec.md), US1/US2.
- Head alvo: `feature/189-channel-restore-ui` (worktree `.specify/queue/worktrees/189-channel-restore-ui`), base `origin/dev` (`d3b09386e` no momento da abertura; 189 constrói sobre 187 já mergeado).

## Pré-condições
- PostgreSQL 18 descartável/local saudável em `127.0.0.1:15433` (container `floraaudit012-postgres-1`, db `flora`).
- `FLORA_DATABASE__POSTGRES_URL=postgres://postgres:postgres@127.0.0.1:15433/flora`, `DATABASE_URL` igual.
- Frontend buildado do worktree (`bun run build`), API do worktree (`./target/debug/flora-api`), preview Vite em `127.0.0.1:4173`.
- `E2E_SCREENSHOT_DIR=/tmp/e2e189-shots` para capturas reais do app.

## Superfície
- CLI/HTTP + contrato DB (cargo test --ignored) + UI real browser (Playwright Chromium headless, Desktop Chrome, viewport padrão Playwright).

## Passos

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Rodar contrato RED/green de messaging `db_deleted_channels_listing_gated_and_isolated` em PG18 | Lista excluídos gated (viewer 403, write 200), isolamento org/workspace, ordem `deleted_at desc`, restore mantém round-trip 187 | sim |
| 2 | `cargo fmt --all -- --check` | sem diff | sim |
| 3 | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 | sim |
| 4 | `cargo deny check bans licenses sources` | exit 0 | sim |
| 5 | `cargo build --workspace` + `cargo test --workspace` | exit 0 (DB contracts ignorados por padrão) | sim |
| 6 | `python3 scripts/ci/check_gate_integrity.py` + `python3 scripts/ci/check_deploy_workflows.py` | oracle PASS (messaging 14/14, total 139); deploy workflows PASS | sim |
| 7 | Frontend: `bun run check`, `bun run lint`, `bun run build`, `bun run test:unit -- --run --project server` | 0 erros/warnings; build ok; testes server verdes | sim |
| 8 | E2E `tests/e2e/seed-flow.e2e.ts` (setup + seed-flow) contra API/preview do worktree | passa: cria canal throwaway, posta mensagem, apaga (soft), seção "Canais excluídos" mostra item, axe WCAG 2.2 AA sem achados na seção, restaurar (POST 200) traz canal de volta com mensagem legível; captura `03b-channel-restored.png` | sim |
| 9 | Confirmar remote CI no head do PR | 4 checks required verdes + e2e-browser observado | sim (após PR) |
| 10 | ACR independente (round 1/2) sem autoavaliação do autor | veredito registrado no PR | sim (subagente) |

## Rollback
- Reverter merge commit no `dev`. Migração 189 (`*_channel_soft_delete.sql` já existia/foi usada no 187? confirmar) — 189 não adiciona migração; apenas leitura/DTO/UI. Sem migração nova, rollback é revert do commit.

## Notas
- Rate limiter in-memory 100/min/IP compartilhado no smoke; o teste inclui dreno determinístico de 61s antes do bloco 3c e antes de notificações (padrão existente).
- O bloco 3c fixa explicitamente `Main Workspace` para evitar fallback para outro workspace após resets de sessão do 1a.
