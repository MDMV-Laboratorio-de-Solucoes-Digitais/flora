# Implementation Plan: Tela de jobs da fábrica no Flora

**Spec**: `specs/229-factory-jobs-screen/spec.md` · **Created**: 2026-12-20 · **Owner repo**: Flora Workspace (`apps/frontend` + rota server-side).

## Summary

Adicionar `(app)/factory` ao frontend canônico, com uma rota server-side (`+server.ts`) que autentica a sessão Flora, exige permissão e consulta o hub (`factory-jobs/1`) com token de serviço injetado. UI read-only: tabela (padrão) e quadro, checklist de aprovação, prévia de mídia acessível.

## Technical Context

| Item | Valor |
|---|---|
| Frontend | SvelteKit + adapter-node, Svelte 5 runes, Tailwind v4, TS strict, shadcn-svelte/bits-ui |
| Server | `+server.ts` no próprio SvelteKit (adapter-node), sem novo serviço |
| Dados | Hub `GET /factory/jobs` (contrato `factory-jobs/1`), token de serviço por env do servidor |
| Testes | Vitest `server` (obrigatório), `client` advisory, Playwright E2E + axe |
| Gate | `bun run check`, `bun run lint`, `bun run test:unit -- --run --project server`, `bun run build`; CI `ci-gate`/`rust-gate` |
| Restrições | Sem import cross-repo; sem token no cliente; RLS/tenant do Flora respeitados; screenshots em PR de UI |

## Constitution Check (Flora v1.4.0)

- **I. Visão e filosofia**: PASS — capacidade interna pequena, sem dependência proprietária; o hub é MDMV.
- **II. Teste do VPS**: PASS — nenhum componente novo de infra; rota no app existente.
- **III. Trait-driven/adaptadores**: PASS — o acesso ao hub é uma porta injetada; UI não conhece HTTP.
- **IV. Rigor de código e lint (NON-NEGOTIABLE)**: PASS por desenho — TS strict, sem `any`, svelte-check, ESLint, sem `console.log`, estados de erro em toda a tela.
- **V. SDD e test-first**: PASS — spec/plan/tasks e testes antes do código.
- **VI. Commits atômicos e disciplina de PR**: PASS — commits por arquivo, `gh` CLI, merge em `dev` com CI verde (ADR-0003); `dev → main` SE-gated.
- **Exceção de complexidade**: nenhuma.

## Data Flow

```
Browser (Svelte 5)
   │  GET /api/factory-jobs (same-origin, Bearer da sessão Flora)
   ▼
Flora server route (+server.ts)
   ├─ valida sessão/permissão (flora-api)
   └─ GET <hub>/factory/jobs  (Bearer de serviço, env do servidor, timeout)
          ▼
      JSON factory-jobs/1 → redigido → UI (tabela/quadro/checklist/mídia)
```

## Authorization

- A rota lê o `Authorization` do usuário e resolve sessão/permissões contra a flora-api (endpoint exato é spike T003 `[NV]`).
- Exige a permissão `factory:read` (nova) ou uma permissão admin existente `[NV]`; nega por padrão; 401/403 sem detalhe.
- O token de serviço do hub vem de `env` do servidor (nunca `$env/dynamic/public`), comparado/enviado só no servidor.
- SWE-only no v1 (NC-3); multiusuário é decisão futura.

## Project Structure

```
apps/frontend/
  src/routes/api/factory-jobs/+server.ts     # authz + proxy + timeout
  src/routes/(app)/factory/+page.svelte      # tela
  src/lib/api/factoryJobs.ts                # cliente tipado
  src/lib/components/factory/               # JobsTable, JobsBoard, ApprovalChecklist, MediaPreview
  src/lib/types/factoryJobs.ts             # tipos do contrato
  tests/unit/factory-jobs-server.test.ts
  tests/unit/factory-jobs-ui.svelte.spec.ts (client, advisory)
  tests/e2e/factory-jobs.e2e.ts              # axe + fluxo
.specify/assessments/flora-factory-jobs-monitor/  # assessment herdado da 202
```

## Phases

| Fase | Entrega | Gate |
|---|---|---|
| 0 | Tipos + fixtures do contrato + testes de derivação de view | vitest |
| 1 | Rota server-side com authz, timeout e mapeamento de erro | vitest server + check |
| 2 | Tabela, filtros, estados loading/erro/vazio | check + vitest |
| 3 | Checklist e quadro com estado na URL | check + vitest |
| 4 | Prévia de mídia acessível | axe + teclado |
| 5 | E2E, screenshots before/after, docs e release | Playwright + CI |

## Risks & Mitigations

- **Permissão concreta desconhecida**: spike T003 lê `flora-api` RBAC antes de codar; sem permissão adequada, ampliar é decisão SE-gated.
- **Hub não mergeado**: desenvolver contra fixtures do contrato; integração real `[NV]` até o merge.
- **Vazamento de token**: token só no server route, teste negativo no cliente.
- **Dados sensíveis**: redigir antes de serializar; nunca logar.
- **E2E pesado (Postgres + API + Playwright)**: fase separada, não bloqueia as fases 0–3.

## Complexity Tracking

Sem dependência nova, sem migração, sem serviço novo. O custo é a rota server-side + UI + E2E.
