# Decision — 141: Gestão de mensagens do próprio autor e autoria escopada à organização

- **Slug**: `141-chat-ownership`
- **Decided**: 2026-12-01
- **Verdict**: go
- **Artifacts reviewed**: intake.md | research.md | problem.md | concept.md

## Scorecard

| Critério | Rating | Justificativa |
|---|---|---|
| Problem validity | strong | API de edição/exclusão e eventos WS existem; UI não expõe nenhum controle. `is_edited` nunca é renderizado. Enriquecimento de autor sem `memberships` reproduz o defeito corrigido em 140. |
| Evidence strength | strong | `channels.rs` (rotas `PATCH`/`DELETE`, `enrich_*` com `find_by_ids`), `ChatLayout.svelte` (apenas `sendMessage`), `mappers.ts` (sem `is_edited`). |
| Value vs. inaction | strong | Fecha paridade de um fluxo central do Seed (corrigir/apagar a própria mensagem) e um vazamento de metadado cross-org. |
| Feasibility / appetite | strong | `small`: sem migration, sem dependência, sem mudança de contrato HTTP. |
| Strategic fit | strong | `OBJETIVO.md` §2 P0 (Comunicação, mensagens persistidas e realtime confiável); Constituição §IV (a11y); ADR-0005 (`TenantTx`). |
| Risk posture | strong | Mudança de leitura (nome/avatar) e de UI; `sender_id`/status HTTP não mudam; rollback = revert. |

## Escore do Bloco 5

`impacto 4 × confiança 5 × fechamento 3 × esforço⁻¹ 4 × risco⁻¹ 4 = 960/3125` (denominador `3125`).
`fechamento = 3`: fecha `BF-CHAT-01` (paridade de edição/exclusão) e `BF-CHAT-02` (autoria escopada); não fecha capítulo do ROADMAP.

## If go — Handoff to `/speckit.specify`

- **In scope**: `flora-core/src/repositories/user_repository.rs`, `flora-api/src/routes/channels.rs`, `flora-tests/src/contract/messaging.rs`, `.github/workflows/rust.yml`, `scripts/ci/check_gate_integrity.py`, `AGENTS.md`, `apps/frontend/src/lib/{api/mappers.ts,types/models.ts,utils/chatActions.ts,components/chat/ChatLayout.svelte,i18n/pt-BR.ts}`, `apps/frontend/tests/unit/*`, `apps/frontend/tests/e2e/seed-flow.e2e.ts`.
- **Out of scope**: edição/exclusão de respostas de thread (mesmo endpoint, UI na próxima fatia), moderação por Admin/Owner, histórico de edições, migrations, mudança de contrato HTTP.
