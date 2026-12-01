# Evidence — 140: Endurecimento do quadro de tarefas

- **Data**: 2026-12-01 · **Branch**: `feature/140-task-board-hardening` · **Base**: `origin/dev@12c39da0fc`
- **Venue**: host local (notebook), `nice` não necessário; Postgres 18 descartável em `127.0.0.1:15441` (`docker run postgres:18-alpine`).
- **Nota de ambiente**: a porta `4173` estava ocupada por um `vite preview` de **outra sessão** (checkout compartilhado, trabalho de landing page) — não foi tocada. O E2E rodou com `E2E_FRONTEND_ORIGIN=http://127.0.0.1:5173` (origem da allowlist CORS padrão) e com a API binária (`target/debug/flora-api`) pré-construída, para não segurar o lock global do cargo durante o `globalSetup`.

| # | Comando / ação | Saída observada | PASS/FAIL | Captura/artefato |
|---|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | `FMT_RC=0` | PASS | — |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | `CLIPPY_RC=0` (só warnings de manifesto pré-existentes) | PASS | — |
| 3 | `cargo deny check bans licenses sources` | `bans ok, licenses ok, sources ok` (`DENY_RC=0`) | PASS | — |
| 4 | `cargo test --workspace` | `148 passed`, `0 failed`, `95 ignored` | PASS | `/tmp/test140.log` |
| 5 | `cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1` | `cargo test: 9 passed, 122 filtered out` | PASS | contrato `db_task_list_hides_cross_org_assignee_name` |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | `gate-integrity: PASS` · `all 11 db contract floors intact (95 total)` | PASS | — |
| 7 | `python3 scripts/ci/check_deploy_workflows.py` e `--self-test` | `deploy-workflows: PASS` · `deploy-workflow-self-test: PASS` | PASS | — |
| 8 | `bun run check` · `bun run lint` · `bun run test:unit -- --run --project server` · `bun run build` | `0 ERRORS 0 WARNINGS` · prettier/eslint ok · `24 files / 106 tests passed` · build `✔ done` | PASS | — |
| 9 | `bun run test:e2e` (`E2E_FRONTEND_ORIGIN=127.0.0.1:5173`, `E2E_SCREENSHOT_DIR`) | `4 passed (2.9m)`; 20 linhas `WCAG 2.2 AA …: sem achados` (inclui `/tasks`, `/tasks (collaborative board)`, `/tasks (dark mode)`, `/settings`) | PASS | 25 PNG em `/tmp/flora-140-captures`; 3 versionados em `captures/` |
| 10 | Leitura da UI `/tasks` (build do ciclo) | Quadro colaborativo com badge de responsável, selects de status/responsável e exclusão inline; nenhum UUID cru exibido | PASS (inspeção de capturas) | `captures/02-tasks-board.png`, `captures/02b-tasks-collaborative-light.png` |
| 11 | Tema escuro `/tasks` | Sem achados axe; contraste e foco preservados | PASS | `captures/17-tasks-dark-mode.png` |

## Cobertura dos requisitos

- **FR-001/FR-002**: `find_member_names_in_tx` (join `memberships`, `organization_id = $1`) usado pelos quatro call sites de enriquecimento; contrato PG18 prova `assignee_name: null` para linha legada cross-org com `assignee_id` preservado, e nome de membro da org resolvido.
- **FR-003**: lockstep `tasks 8 -> 9` (`95` total) em `.github/workflows/rust.yml`, `scripts/ci/check_gate_integrity.py` e `AGENTS.md`; `check_gate_integrity.py` PASS.
- **FR-004**: `resolveAssigneeLabel(..., unknownLabel)` nunca devolve UUID; fallback do usuário atual usa nome/e-mail/`tasks.you`; Vitest cobre as quatro ramificações.
- **FR-005**: `<select>` restaurado ao valor persistido quando a mutação lança (`resolveSelectOutcome(isApplied, …)`); caminho de sucesso recarrega a lista; `unassign` pela opção vazia continua funcionando.
- **FR-006**: foco devolvido ao botão "Excluir" no cancelamento e para `#task-board`/`#task-list-title` quando o cartão é removido; banners `role="alert"`/`role="status"`; `aria-busy={isMutating}`.
- **FR-007**: Vitest `server` (`24` arquivos / `106` testes) e E2E `4 passed` com `0` achados WCAG 2.2 AA.

## Agentic Code Review

- Rodada 1 (`ACR140TaskBoard`, contexto/provider independente): **Verdict: correct**, sem blockers; 3 achados não bloqueantes (dois `medium`, um `low`).
- Correções aplicadas antes da rodada 2: flag `isMutating` alimentando `aria-busy`; foco de fallback `#task-list-title` quando o quadro desmonta; `catch` estreitado para a requisição (recarga com tratamento próprio, sem reverter mutação aceita).
- Rodada 2 (`ACR140Round2`): ver `validate.md`.

## `[NV]`

- CI remoto no head do PR, ACR pós-push, promoção `dev -> main` e deploy em produção não são observados por esta evidência local.
