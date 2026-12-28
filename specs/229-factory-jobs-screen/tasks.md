# Tasks: Tela de jobs da fábrica no Flora

**Inputs**: `spec.md` · `plan.md` · `checklists/requirements.md` · assessment 202 herdado
**Formato**: `- [ ] T### Descrição com caminho exato — Bloqueado por: T###`
**Waiver**: T001–T016 marcadas `[x]` com evidência local; T017 permanece `[ ]` até PR/CI remoto/merge.

## Fase 0 — Tipos e fixtures

- [x] T001 [P] Definir tipos do contrato em `apps/frontend/src/lib/types/factoryJobs.ts` com teste de parse em `apps/frontend/tests/unit/factory-jobs-types.test.ts` — Bloqueado por: nenhum. (FR-001, FR-004)
- [x] T002 [P] Criar fixtures `apps/frontend/tests/fixtures/factory-jobs/{ok,stale,error}.json` a partir de `factory-jobs/1` — Bloqueado por: nenhum. (FR-004, FR-005, FR-012)

## Fase 1 — Rota server-side

- [x] T003 Spike: mapear resolvedor de sessão/permissões em `flora-api` e registrar em `docs/research/factory-jobs-authz.md` (sem código) — Bloqueado por: nenhum. (FR-002)
- [x] T004 Escrever testes da rota (401, 403, 200, timeout, erro do hub) em `apps/frontend/tests/unit/factory-jobs-server.test.ts` (TDD) — Bloqueado por: T003. (FR-001, FR-002, FR-003, FR-009, FR-011)
- [x] T005 Implementar `apps/frontend/src/routes/api/factory-jobs/+server.ts` (authz, token de serviço do env, timeout, mapeamento de erro) — Bloqueado por: T004. (FR-001, FR-002, FR-003, FR-009, FR-011)
- [x] T006 Definir a permissão `factory:read` (seed/API) ou mapear uma existente; se exigir Rust, abrir tarefa no repo do Flora e escalar ao SE — Bloqueado por: T003. (FR-002)

## Fase 2 — Triagem

- [x] T007 Escrever teste do componente de tabela em `apps/frontend/tests/unit/factory-jobs-table.svelte.spec.ts` (TDD) — Bloqueado por: T001, T002. (FR-004, FR-005)
- [x] T008 Implementar `apps/frontend/src/lib/components/factory/JobsTable.svelte` com colunas estado/fonte/timestamp/dono/links e ordenação risco→idade — Bloqueado por: T007. (FR-004, FR-005)
- [x] T009 Implementar a página `apps/frontend/src/routes/(app)/factory/+page.svelte`, entrada na sidebar e chaves i18n em `src/lib/i18n/pt-BR.ts` — Bloqueado por: T005, T008. (FR-004, FR-009)
- [x] T010 Implementar filtros, refresh controlado e estados loading/erro/vazio em `apps/frontend/src/lib/components/factory/JobsFilters.svelte` — Bloqueado por: T009. (FR-005, FR-009)

## Fase 3 — Checklist e formatos

- [x] T011 Escrever teste e implementar `apps/frontend/src/lib/components/factory/ApprovalChecklist.svelte` (`pass|fail|unknown|na` + âncora, `N/A` de UI) (TDD) — Bloqueado por: T009. (FR-006)
- [x] T012 Escrever teste e implementar `apps/frontend/src/lib/components/factory/JobsBoard.svelte` (quadro com WIP e estado na URL) (TDD) — Bloqueado por: T009. (FR-007)

## Fase 4 — Mídia

- [x] T013 Escrever teste e implementar `apps/frontend/src/lib/components/factory/MediaPreview.svelte` (popover/diálogo acessível, alt/legenda, teclado e toque) (TDD) — Bloqueado por: T009. (FR-008)

## Fase 5 — A11y, E2E e entrega

- [x] T014 Rodar axe e navegação por teclado no fluxo e corrigir violações WCAG 2.2 AA em `apps/frontend/tests/e2e/factory-jobs-a11y.e2e.ts` — Bloqueado por: T010, T011, T012, T013. (FR-010)
- [x] T015 E2E Playwright do fluxo e capturas before/after em `.specify/validations/229-factory-jobs-screen/captures/` (UI-change PR) — Bloqueado por: T014. (FR-012)
- [x] T016 Produzir `validate.md` (R4) e `release.md` (R7) em `.specify/{validations,releases}/229-factory-jobs-screen/` e atualizar docs de operação/rollback — Bloqueado por: T015.
- [ ] T017 Rodar `bun run check`, `lint`, `test:unit --run --project server`, `build`; abrir PR via `gh` com mídia e `Refs`; merge em `dev` só com CI verde (ADR-0003) — Bloqueado por: T016.
