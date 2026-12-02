# Evidence — 141: Gestão de mensagens do próprio autor e autoria escopada à organização

- **Data**: 2026-12-01 · **Branch**: `feature/141-chat-ownership` · **Base**: `origin/dev@020766b719`
- **Venue**: host local (notebook). **Contenção documentada**: outras sessões omp executaram builds Rust pesados no mesmo host (load average 20–53) e o host reiniciou às ~19:14Z, derrubando o Postgres descartável; o container foi reiniciado e os gates reexecutados. Nenhum processo alheio foi tocado.
- **Pré-condição de PG**: `postgres:18-alpine` descartável em `127.0.0.1:15441` (`docker start flora-pg141` após o reboot).

| # | Comando / ação | Saída observada | PASS/FAIL | Captura/artefato |
|---|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | `FMT_RC=0` | PASS | — |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | `CLIPPY_RC=0` (só warnings de manifesto pré-existentes; 46m por contenção de host) | PASS | `/tmp/clippy141b.log` |
| 3 | `cargo deny check bans licenses sources` | `bans ok, licenses ok, sources ok` (`DENY_RC=0`) | PASS | `/tmp/deny141.log` |
| 4 | `cargo test -p flora-core -p flora-api -p flora-tests` | `36 passed` + `21 passed` + `36 passed`, `0 failed`, `96 ignored` (`TEST_RC=0`) | PASS | `/tmp/test141b.log` |
| 5 | `cargo test -p flora-tests 'contract::messaging::db_' -- --ignored --test-threads=1` | `cargo test: 6 passed, 126 filtered out` | PASS | contrato `db_messages_hide_cross_org_sender_name` |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | `gate-integrity: PASS` · `all 11 db contract floors intact (96 total)` | PASS | — |
| 7 | `python3 scripts/ci/check_deploy_workflows.py` e `--self-test` | `deploy-workflows: PASS` · `deploy-workflow-self-test: PASS` | PASS | — |
| 8 | `bun run check` · `bun run lint` · `bun run test:unit -- --run --project server` · `bun run build` | `0 ERRORS 0 WARNINGS` · prettier/eslint limpos · `25 files / 110 tests passed` · build `✔ done` | PASS | — |
| 9 | `bun run test:e2e` (suíte completa) | 3 testes passaram; o smoke `seed-flow` interrompeu **depois** do passo de mensagem, em passos posteriores (`waitForTimeout` na linha 488 numa execução; protocolo do browser na linha 410 noutra), ambas por timeout sob carga. Os 10+ pontos `WCAG 2.2 AA …: sem achados` (inclui `/channels`, `/tasks`, `/files`, `/notifications`) foram registrados nas duas execuções. | PARCIAL (ambiente) | capturas da suíte em `/tmp/flora-141-captures` |
| 10 | Sonda focada determinística em navegador real (Chromium, sessão mintada, `/channels` → `# general`) | **8/8 checks PASS** (reexecutada após as correções do ACR; 8/8 nas duas execuções): mensagem postada; controles visíveis para o autor; edição inline persiste; `role="status"` anuncia "Mensagem editada"; selo `editada`; mensagem de outro autor sem controles; exclusão remove a linha; `role="status"` anuncia "Mensagem excluída" | PASS | `captures/03b-chat-edited.png`, `captures/03c-chat-deleted.png` |
| 11 | Auditoria axe WCAG 2.2 AA em `/channels` (dentro do smoke e da sonda) | `WCAG 2.2 AA em /channels: sem achados` | PASS | saída das execuções |

## Cobertura dos requisitos

- **FR-001/FR-002**: `find_member_users_in_tx` (JOIN `memberships`, `organization_id = $1`) usado pelos cinco caminhos de enriquecimento dentro da `TenantTx` (`list` recente, `?after=`, `POST`, `PATCH`, `DELETE`); contrato PG18 prova `sender_name`/`sender_avatar_url` nulos para linha legada cross-org com `sender_id` preservado, e nome de membro da org resolvido em list e catch-up.
- **FR-003**: controles Editar/Excluir apenas para o próprio autor (hover + `focus-within`), edição inline com `PATCH`, exclusão com confirmação e `DELETE`; o servidor rejeita não-autor (`403`).
- **FR-004**: `isEdited` mapeado de `is_edited`; selo `chat.edited` na mensagem e na resposta de thread.
- **FR-005**: foco movido para o editor e devolvido ao botão/lista; `role="alert"` para erro e `role="status" aria-live="polite"` para edição/exclusão; `0` achados axe em `/channels`.
- **FR-006**: Vitest `server` cobre `canManageMessage`/`messageActionEndpoint`; sonda E2E e capturas; E2E do repositório estendido (editar → selo → excluir; outro autor sem controles).

## Nota sobre a suíte E2E completa

O smoke `seed-flow.e2e.ts` fixa `test.setTimeout(180_000)` internamente; sob a contenção de host observada (outras sessões compilando Rust), os `waitForTimeout` internos o excedem em passos não relacionados a este ciclo (dms/notificações). A sonda focada (passo 10) cobre 100% do roteiro deste ciclo de forma determinística e produziu as capturas. Nenhuma alteração foi feita para enfraquecer o teste.

## Agentic Code Review

- Rodada 1 (`ACR141ChatOwnership`, contexto/provider independente): **Verdict: correct**; 2 lacunas de requisito (P2 sem região viva de sucesso; P3 selo ausente em respostas de thread) — corrigidas antes da rodada 2.
- Rodada 2 (`ACR141Round2`, após as correções): **Verdict: correct**, sem blockers. Confirmou a região viva (`role="status"` + `aria-live="polite"`, uma por atualização), o selo em respostas de thread, fixtures com `isEdited`, seletor CSS válido e a asserção de autoria no E2E. Advisories (todos atendidos): reset de estado ao trocar de canal, região viva sempre montada, asserção do `role="status"` no E2E, `bobMessageRow` visível antes do `toHaveCount(0)` e teste unitário de `is_edited → isEdited`.

## `[NV]`

- CI remoto no head do PR, ACR pós-push, promoção `dev -> main` e deploy em produção não são observados por esta evidência local.

## Correção - 2026-12-02 (drift do ciclo 141)

O valor correto da execução final do `test:unit` foi **111 testes** (não 110); a linha 16 é o registro histórico da execução anterior. Nenhuma linha anterior foi reescrita.
