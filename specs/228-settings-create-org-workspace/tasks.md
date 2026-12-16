# Tasks: 228 — Settings: criar organização e workspace com retorno real

**Input**: Design documents from `/specs/228-settings-create-org-workspace/`

**Prerequisites**: plan.md, spec.md

**Format**: `[ID] [P?] [Story] Descrição`

## Phase 1: Setup

- [x] T001 [US1] Criar `$lib/utils/slug.ts` com normalização de slug + chaves de i18n novas (`workspace.created`, `error.createWorkspace`; o rótulo `org.slug` já existia) em `apps/frontend/src/lib/i18n/pt-BR.ts`

## Phase 2: Foundational

N/A (frontend-only, sem infraestrutura compartilhada além do util acima)

## Phase 3: US1 (P1) — Organização

- [x] T002 [US1] `OrganizationManager.svelte`: campo slug (auto-derivado do nome, editável), POST `{name, slug}`, sucesso (`org.created`, limpa campos) e erro (`apiErrorMessage(…, 'error.createOrganization')`), botão desabilitado com nome/slug vazios
- [x] T003 [P] [US1] `OrganizationManager.svelte.spec.ts` (browser headless): 201 → mensagem + campos limpos + payload `{name, slug}`; 422 → mensagem traduzida; nome vazio → botão desabilitado

## Phase 4: US2 (P2) — Workspace

- [x] T004 [US2] `WorkspaceCreate.svelte`: sucesso (`workspace.created`, limpa campo) e erro (`apiErrorMessage(…, 'error.createWorkspace')`), botão desabilitado com nome vazio
- [x] T005 [P] [US2] `WorkspaceCreate.svelte.spec.ts` (browser headless): 201 → confirmação + campo limpo; 403 → mensagem traduzida mostra o motivo do backend

## Phase 5: Polish

- [x] T006 [P] Gate frontend: `bun run check`, `bun run lint`, `bun run test:unit -- --run --project server`, specs focados do projeto client; `python3 scripts/ci/check_gate_integrity.py`
- [ ] T007 Tríade e entrega: roteiro de testes executado com evidência, validate.md + release.md, PR com ACR independente e CI verde no head exato, merge em `dev`

## Dependencies

- T002 depende de T001; T003 de T002; T004 de T001; T005 de T004; T006 de T003+T005; T007 de T006.
