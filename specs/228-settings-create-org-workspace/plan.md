# Implementation Plan: 228 — Settings: criar organização e workspace com retorno real

**Branch**: `feature/228-settings-create-org-workspace` | **Date**: 2026-12-16 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/228-settings-create-org-workspace/spec.md`

## Summary

Corrigir os dois formulários de criação da tela de configurações: (1) o de organização passa a enviar `slug` (normalizado do nome, editável) junto do `name` e exibe sucesso/erro; (2) o de workspace passa a exibir sucesso/erro. Sem mudanças de backend: o endpoint já aceita `{name, slug}` e o de workspace já devolve erros tipados — hoje o frontend descarta ambos.

## Technical Context

**Language/Version**: TypeScript 5 / Svelte 5 (runes) em `apps/frontend`

**Primary Dependencies**: SvelteKit 3, `ApiClient` (`src/lib/api/client.ts`), `apiErrorMessage`/`t` (`src/lib/i18n`), `vitest-browser-svelte` + Playwright Chromium headless

**Storage**: N/A (frontend)

**Testing**: Vitest browser project (`client`, headless Chromium) para os novos specs; projeto `server` como regressão required

**Target Platform**: Web (baseline amplamente disponível)

**Project Type**: web app (frontend do monorepo Flora)

**Performance Goals**: N/A (interações triviais)

**Constraints**: PT-BR via `t[...]`; sem `export let`/`on:click` (runes); sem `allow` novo; sem mudança de contrato de API

**Scale/Scope**: 2 componentes, 1 arquivo de i18n, 2 specs novos

## Constitution Check

- Correção em `dev` via PR com tríade (CI head exato + roteiro + ACR) — planejado no fechamento (validate/release + PR).
- Evidência append-only e fontes citadas no assess (`decision.md`, `research.md`).
- Nenhum gate/proteção alterado; nenhum merge em `main`.

## Project Structure

### Documentation (this feature)

```text
specs/228-settings-create-org-workspace/
├── spec.md
├── plan.md
├── tasks.md
├── checklist.md
├── analyze.md
└── converge.md
```

### Source (repository paths)

```text
apps/frontend/src/lib/components/organization/OrganizationManager.svelte      # fix US1
apps/frontend/src/lib/components/organization/OrganizationManager.svelte.spec.ts  # teste US1
apps/frontend/src/lib/components/workspace/WorkspaceCreate.svelte             # fix US2
apps/frontend/src/lib/components/workspace/WorkspaceCreate.svelte.spec.ts     # teste US2
apps/frontend/src/lib/i18n/pt-BR.ts                                           # chaves novas
apps/frontend/src/lib/utils/slug.ts (novo, se necessário)                    # normalização de slug compartilhável
```

**Structure Decision**: frontend-only, dentro do app canônico `apps/frontend`; testes de componente no padrão do repo (`*.svelte.spec.ts`, projeto browser headless).

## Phase 0: Outline & Research

Nenhuma pesquisa nova necessária: o contrato do endpoint (`CreateOrgRequest {name, slug}`), o 422 do axum e o fluxo canônico (`select-org`) foram provados no assess (`research.md`, claims C-1..C-9). A única incógnita carregada (causa do workspace, NC-1) não bloqueia: o feedback explícito a torna diagnosticável, e o teste cobre os dois estados.

## Phase 1: Design & Contracts

- Sem `data-model.md`/`contracts/` novos: nenhuma entidade ou endpoint muda.
- Normalização de slug: `name.normalize('NFD').replace(/\p{M}/gu,'').toLowerCase().trim().replace(/[^a-z0-9]+/g,'-').replace(/^-+|-+$/g,'')` em util testável (`$lib/utils/slug.ts`).
- Erros: `apiErrorMessage(error, 'error.createOrganization' | 'error.createWorkspace')`; sucesso: `format('org.created', {name})` e `format('workspace.created', {name})`.

## Constitution Check (re-check pós-design)

PASS: nenhuma violação adicionada; escopo frontend; sem novo `allow`.

## Complexity Tracking

Nenhuma violação a justificar.
